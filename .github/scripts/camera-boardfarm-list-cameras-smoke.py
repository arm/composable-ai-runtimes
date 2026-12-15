# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Pytest camera discovery smoke probe for the board-farm Compose deployment."""

from __future__ import annotations

import json
import os
import socket
import time
from collections.abc import Iterator
from pathlib import Path

import pytest
from media_smoke.artifacts import (
    write_command_transcript,
    write_text_artifact,
)
from media_smoke.commands import CommandResult
from media_smoke.commands import run_command as run_shell_command
from media_smoke.compose import (
    ComposeRuntime,
    build_compose_command,
    cleanup_compose,
    get_compose_logs,
    has_compose_service_exited,
    is_compose_service_running,
    write_compose_diagnostics,
)
from media_smoke.grpc import (
    RETRYABLE_DISCOVERY_RESULTS,
    CameraResponseError,
    classify_grpcurl_failure,
    parse_camera_output,
    summarize_command_output,
    validate_camera_names,
)
from media_smoke.helpers import with_timeout
from media_smoke.media_service import MEDIA_STARTUP_FAILURE_PATTERN
from media_smoke.network import can_connect_to_tcp
from media_smoke.time import get_utc_now

REPO_ROOT = Path(__file__).resolve().parents[2]
COMPOSE_FILE = REPO_ROOT / "services" / "media" / "compose.yaml"
TEST_RESULTS_DIR = REPO_ROOT / "test-results" / "camera-boardfarm-list-cameras-smoke"
SERVICE_NAME = "media-service"
GRPC_HOST = "127.0.0.1"
GRPC_PORT = 50051
STARTUP_TIMEOUT_SECONDS = 60
CAMERA_DISCOVERY_TIMEOUT_SECONDS = 60
POLL_INTERVAL_SECONDS = 2
GRPC_TARGET = f"{GRPC_HOST}:{GRPC_PORT}"
GRPCURL_BINARY_ENV = "GRPCURL_BIN"
GRPCURL_DEFAULT_BINARY = "grpcurl"
MEDIA_SERVICE_PROTO = (
    REPO_ROOT / "services" / "media" / "proto" / "media_service.proto"
)
MEDIA_SERVICE_PROTO_ARG = MEDIA_SERVICE_PROTO.name
LIST_DEVICES_METHOD = "cairn.media.v1.MediaService/ListDevices"

JsonObject = dict[str, object]


def run_command(*args: str) -> CommandResult:
    return run_shell_command(*args, cwd=REPO_ROOT)


@with_timeout(
    STARTUP_TIMEOUT_SECONDS,
    interval_seconds=POLL_INTERVAL_SECONDS,
    on_timeout=lambda: (
        False,
        "timed out waiting for media service startup readiness",
    ),
)
def wait_for_startup(runtime: ComposeRuntime) -> tuple[bool, str] | None:
    logs = get_compose_logs(COMPOSE_FILE, cwd=REPO_ROOT, runtime=runtime)
    for line in logs.splitlines():
        if MEDIA_STARTUP_FAILURE_PATTERN.search(line):
            return False, f"media service startup failed: {line.strip()}"
    if has_compose_service_exited(
        COMPOSE_FILE,
        SERVICE_NAME,
        cwd=REPO_ROOT,
        runtime=runtime,
    ):
        return False, "media-service process exited during startup"
    if (
        is_compose_service_running(
            COMPOSE_FILE,
            SERVICE_NAME,
            cwd=REPO_ROOT,
            runtime=runtime,
        )
        and can_connect_to_tcp(GRPC_HOST, GRPC_PORT)
        and "starting media API server" in logs
    ):
        return True, "media service is running and accepting TCP connections"
    return None

def build_initial_metadata(runtime: ComposeRuntime) -> JsonObject:
    return {
        "started_at": get_utc_now(),
        "compose_file": str(COMPOSE_FILE.relative_to(REPO_ROOT)),
        "compose_container_engine": runtime.container_engine,
        "compose_project_name": runtime.project_name,
        "compose_uses_sudo": runtime.use_sudo,
        "compose_builds_image": runtime.build_image,
        "expected_camera_name_pattern": os.environ.get(
            "CAMERA_BOARDFARM_EXPECTED_CAMERA_NAME_PATTERN"
        ),
        "grpcurl_binary": os.environ.get(GRPCURL_BINARY_ENV, GRPCURL_DEFAULT_BINARY),
        "grpc_target": GRPC_TARGET,
        "grpc_proto": MEDIA_SERVICE_PROTO_ARG,
        "hostname": socket.gethostname(),
        "result": "started",
    }


def run_grpcurl_list_cameras() -> CommandResult:
    grpcurl_binary = os.environ.get(GRPCURL_BINARY_ENV, GRPCURL_DEFAULT_BINARY)
    return run_command(
        grpcurl_binary,
        "-plaintext",
        "-import-path", str(MEDIA_SERVICE_PROTO.parent),
        "-proto",
        MEDIA_SERVICE_PROTO_ARG,
        "-d",
        '{"deviceType": "DEVICE_TYPE_CAMERA"}',
        GRPC_TARGET,
        LIST_DEVICES_METHOD,
    )


def fail_with_result(metadata: JsonObject, result: str, message: str) -> None:
    metadata["result"] = result
    pytest.fail(message)


def cleanup_and_record(metadata: JsonObject, runtime: ComposeRuntime) -> None:
    cleanup_result = cleanup_compose(
        COMPOSE_FILE,
        cwd=REPO_ROOT,
        runtime=runtime,
    )
    metadata["cleanup_exit_code"] = cleanup_result.returncode
    if cleanup_result.returncode != 0:
        write_command_transcript(
            TEST_RESULTS_DIR, "compose-cleanup.txt", cleanup_result
        )


def start_media_service(metadata: JsonObject, runtime: ComposeRuntime) -> None:
    compose_args = ["up", "-d"]
    compose_args.append("--build" if runtime.build_image else "--no-build")

    up_result = run_command(
        *build_compose_command(COMPOSE_FILE, *compose_args, runtime=runtime)
    )
    metadata["compose_up_exit_code"] = up_result.returncode
    if up_result.returncode != 0:
        write_command_transcript(TEST_RESULTS_DIR, "compose-up.txt", up_result)
        fail_with_result(
            metadata,
            "compose_start_failed",
            "Media Service Compose startup command failed. See compose-up.txt.",
        )


def verify_media_service_started(
    metadata: JsonObject, runtime: ComposeRuntime
) -> None:
    ready, startup_message = wait_for_startup(runtime)
    metadata["startup_ready"] = ready
    metadata["startup_result"] = startup_message
    if not ready:
        fail_with_result(metadata, "startup_readiness_failed", startup_message)


def call_grpc_list_cameras(
    metadata: JsonObject,
    discovery_attempts: int,
) -> CommandResult:
    result = run_grpcurl_list_cameras()
    metadata["camera_discovery_attempts"] = discovery_attempts
    metadata["camera_discovery_timeout_seconds"] = CAMERA_DISCOVERY_TIMEOUT_SECONDS
    metadata["list_cameras_exit_code"] = result.returncode
    write_text_artifact(TEST_RESULTS_DIR, "list-cameras.json", result.stdout)
    return result


def verify_list_cameras_output(
    metadata: JsonObject,
    result: CommandResult,
    expected_name_pattern: str | None,
) -> tuple[bool, str]:
    try:
        document = parse_camera_output(result.stdout)
    except CameraResponseError as err:
        fail_with_result(
            metadata,
            "unexpected_list_cameras_response",
            str(err),
        )

    valid, validation_reason = validate_camera_names(
        document,
        expected_name_pattern,
    )
    metadata["camera_count"] = len(document["devices"])
    metadata["list_cameras_validation_result"] = validation_reason
    return valid, validation_reason


def verify_camera_discovery_via_grpc(metadata: JsonObject) -> None:
    discovery_deadline = time.monotonic() + CAMERA_DISCOVERY_TIMEOUT_SECONDS
    discovery_attempts = 0
    expected_name_pattern = os.environ.get(
        "CAMERA_BOARDFARM_EXPECTED_CAMERA_NAME_PATTERN"
    )
    last_result = "camera_discovery_timeout"
    last_message = "timed out waiting for camera discovery"

    while time.monotonic() < discovery_deadline:
        discovery_attempts += 1
        grpcurl_result = call_grpc_list_cameras(metadata, discovery_attempts)

        if grpcurl_result.returncode != 0:
            write_command_transcript(
                TEST_RESULTS_DIR, "list-cameras-command.txt", grpcurl_result
            )
            result = classify_grpcurl_failure(grpcurl_result)
            if result not in RETRYABLE_DISCOVERY_RESULTS:
                fail_with_result(
                    metadata,
                    result,
                    (
                        "grpcurl camera discovery call failed with "
                        f"{result}. See list-cameras-command.txt.\n"
                        f"{summarize_command_output(grpcurl_result)}"
                    ),
                )

            last_result = result
            last_message = (
                "grpcurl camera discovery call did not become ready before timeout: "
                f"{result}. See list-cameras-command.txt."
            )
            metadata["list_cameras_validation_result"] = result
            time.sleep(POLL_INTERVAL_SECONDS)
            continue

        valid, validation_reason = verify_list_cameras_output(
            metadata,
            grpcurl_result,
            expected_name_pattern,
        )
        if valid:
            return

        last_result = "unexpected_list_cameras_response"
        last_message = validation_reason
        time.sleep(POLL_INTERVAL_SECONDS)

    fail_with_result(metadata, last_result, last_message)


@pytest.fixture(scope="module")
def compose_runtime() -> ComposeRuntime:
    container_engine = os.environ.get("CONTAINER_ENGINE", "docker")
    return ComposeRuntime(
        container_engine=container_engine,
        project_name=os.environ.get("COMPOSE_PROJECT_NAME"),
        use_sudo=container_engine == "podman",
        build_image=container_engine != "podman",
    )


@pytest.fixture(scope="module")
def metadata(compose_runtime: ComposeRuntime) -> Iterator[JsonObject]:
    metadata = build_initial_metadata(compose_runtime)
    try:
        yield metadata
    finally:
        metadata["finished_at"] = get_utc_now()
        write_compose_diagnostics(
            TEST_RESULTS_DIR,
            COMPOSE_FILE,
            metadata,
            cwd=REPO_ROOT,
            runtime=compose_runtime,
        )
        cleanup_and_record(metadata, compose_runtime)
        write_text_artifact(
            TEST_RESULTS_DIR,
            "metadata.json",
            json.dumps(metadata, indent=2, sort_keys=True),
        )


def test_camera_listing_rejects_mixed_device_types() -> None:
    with pytest.raises(CameraResponseError, match="DEVICE_TYPE_MICROPHONE"):
        parse_camera_output(
            '{"devices": [{"id": "7", "name": "Webcam"}, '
            '{"id": "8", "name": "USB Mic", "deviceType": "DEVICE_TYPE_MICROPHONE"}]}'
        )


def test_camera_boardfarm_list_cameras_smoke(
    metadata: JsonObject, compose_runtime: ComposeRuntime
) -> None:
    start_media_service(metadata, compose_runtime)
    verify_media_service_started(metadata, compose_runtime)
    verify_camera_discovery_via_grpc(metadata)
    metadata["result"] = "passed"
