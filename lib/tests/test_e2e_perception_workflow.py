# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import asyncio
import os
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

import pytest
from cairn import (
    FrameRate,
    Resolution,
    StreamConfiguration,
    StreamFormat,
)
from cairn.perception import (
    DeploymentValidationError,
    Perception,
    PerceptionError,
    PerceptionWorkflow,
    SessionState,
    ValidationResult,
)

pytestmark = pytest.mark.e2e
PERCEPTION_ROOT = Path(__file__).resolve().parents[2] / "services/perception"
COMPOSE_COMMAND = (
    "docker",
    "compose",
    "-f",
    "compose.yaml",
    "-f",
    "tests/e2e/compose.yaml",
)
COMPOSE_ENVIRONMENT = {
    **os.environ,
    "COMPOSE_PROJECT_NAME": f"python-sdk-e2e-{os.getpid()}",
    # Give the first inference time to finish within the SDK's 30-second deadline.
    "CAIRN_RESULTS_SAMPLE_WAIT_MS": "25000",
}


def test_python_sdk_lists_running_and_stopped_sessions(
    perception_endpoint: str,
) -> None:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow("python-sdk-list-sessions", source)
    workflow.infer("objects", "yolo26n-320")

    async def run() -> None:
        service = await Perception.connect(perception_endpoint)
        assert await service.list_sessions() == []

        session = await service.deploy(workflow)
        try:
            listed = await service.list_sessions()
            assert [(item.id, item.workflow_name) for item in listed] == [
                (session.id, "python-sdk-list-sessions")
            ]
        finally:
            await session.stop()

        stopped = await service.list_sessions()
        assert [item.id for item in stopped] == [session.id]

    asyncio.run(run())


def test_python_sdk_gets_a_session_from_the_service(
    perception_endpoint: str,
) -> None:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow("python-sdk-get-session", source)
    workflow.infer("objects", "yolo26n-320")

    async def run() -> None:
        service = await Perception.connect(perception_endpoint)
        session = await service.deploy(workflow)
        try:
            fetched = await service.get_session(session.id)
            assert fetched.id == session.id
            assert fetched.workflow_name == "python-sdk-get-session"
            assert any(
                stage.name == "objects" and stage.model_id == "yolo26n-320"
                for stage in fetched.stages
            )
        finally:
            await session.stop()

        stopped = await service.get_session(session.id)
        assert stopped.id == session.id

    asyncio.run(run())


def test_python_sdk_rejects_a_missing_session(
    perception_endpoint: str,
) -> None:
    async def run() -> None:
        service = await Perception.connect(perception_endpoint)
        with pytest.raises(
            PerceptionError,
            match="NotFound: requested resource was not found",
        ):
            await service.get_session("missing-session")

    asyncio.run(run())


def test_python_sdk_reads_session_status_from_the_service(
    perception_endpoint: str,
) -> None:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow("python-sdk-session-status", source)
    workflow.infer("objects", "yolo26n-320")

    async def run() -> None:
        service = await Perception.connect(perception_endpoint)
        session = await service.deploy(workflow)
        try:
            running = await session.get_status()
            assert running.status.state in (
                SessionState.Starting,
                SessionState.Running,
            )
            assert running.disabled_stage_ids == []
        finally:
            await session.stop()

        stopped = await session.get_status()
        assert stopped.status.state == SessionState.Stopped

    asyncio.run(run())


def test_python_sdk_get_and_list_handles_share_session_snapshot(
    perception_endpoint: str,
) -> None:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow("python-sdk-shared-snapshot", source)
    workflow.infer("objects", "yolo26n-320")

    async def run() -> None:
        service = await Perception.connect(perception_endpoint)
        session = await service.deploy(workflow)
        try:
            fetched = await service.get_session(session.id)
            listed = next(
                handle
                for handle in await service.list_sessions()
                if handle.id == session.id
            )
        finally:
            await session.stop()

        fetched_snapshot = await fetched.get_status()
        listed_snapshot = await listed.get_status()

        fetched_info = fetched_snapshot.status.info
        listed_info = listed_snapshot.status.info
        assert (
            fetched_snapshot.status.state,
            fetched_info.code if fetched_info else None,
            fetched_info.message if fetched_info else None,
            fetched_snapshot.disabled_stage_ids,
        ) == (
            listed_snapshot.status.state,
            listed_info.code if listed_info else None,
            listed_info.message if listed_info else None,
            listed_snapshot.disabled_stage_ids,
        )

    asyncio.run(run())


def test_python_sdk_fails_to_deploy_a_broken_workflow(
    perception_endpoint: str,
) -> None:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow("not-a-real-workflow", source)

    async def run() -> tuple[ValidationResult, DeploymentValidationError]:
        service = await Perception.connect(perception_endpoint)
        validation = await service.validate(workflow)

        with pytest.raises(DeploymentValidationError) as error:
            await service.deploy(workflow)

        return validation, error.value

    validation, error = asyncio.run(run())

    # service.validate should return errors
    expected_issues = [
        (
            "INFERENCE_STAGE_REQUIRED",
            "workflow must define at least one inference stage",
            "stages",
            None,
        )
    ]
    assert not validation.valid
    assert [
        (issue.code, issue.message, issue.field_path, issue.stage_id)
        for issue in validation.errors
    ] == expected_issues

    # and deployment should raise.
    assert [
        (issue.code, issue.message, issue.field_path, issue.stage_id)
        for issue in error.issues
    ] == expected_issues


@pytest.mark.usefixtures("perception_endpoint")
def test_python_sdk_get_result(tmp_path: Path) -> None:
    """Build the SDK wheel on the host and test it inside Perception's IPC namespace."""
    client = Path(__file__).with_name("get_result.py")
    subprocess.run(
        ["uv", "build", "--wheel", "--out-dir", tmp_path],
        cwd=client.parents[1],
        check=True,
        timeout=1800,
    )
    (wheel,) = tmp_path.glob("*.whl")
    try:
        compose("build", "frame-client")
        result = compose(
            "run",
            "--rm",
            "--no-deps",
            "-T",
            "--volume",
            f"{wheel}:/app/{wheel.name}:ro",
            "--volume",
            f"{client}:/app/get_result.py:ro",
            "--entrypoint",
            "sh",
            "frame-client",
            "-ec",
            "uv pip install --offline --no-deps /app/*.whl && "
            "/app/.venv/bin/python -m pytest -m e2e get_result.py",
        )
        print(result.stdout)
    except subprocess.CalledProcessError as error:
        pytest.fail(f"{error.stdout}\n{error.stderr}")


@pytest.fixture
def perception_endpoint(
    request: pytest.FixtureRequest,
) -> Iterator[str]:
    try:
        compose(
            "up",
            "--build",
            "--detach",
            "--wait",
            "--wait-timeout",
            "180",
            "messaging-service",
            "perception-service",
        )
        yield f"http://{published_address('perception-service', 50053)}"
    except BaseException as error:
        print_compose_logs()
        message = getattr(error, "stderr", None) or getattr(error, "stdout", None)
        if message:
            raise RuntimeError(message) from error
        raise
    finally:
        test_call_failed = bool(
            getattr(request.node, "_cairn_test_call_failed", False)
        )
        if test_call_failed:
            print_compose_logs()
        cleanup = subprocess.run(
            [*COMPOSE_COMMAND, "down", "--volumes", "--remove-orphans"],
            cwd=PERCEPTION_ROOT,
            env=COMPOSE_ENVIRONMENT,
            check=False,
            capture_output=True,
            text=True,
            timeout=180,
        )
        if (
            cleanup.returncode
            and not test_call_failed
            and sys.exception() is None
        ):
            raise RuntimeError(cleanup.stderr)
        if cleanup.returncode:
            print(f"\n=== Docker Compose cleanup failed ===\n{cleanup.stderr}")


def print_compose_logs() -> None:
    try:
        print(
            "\n=== Python SDK E2E Compose logs ===\n"
            + compose("logs", "--no-color").stdout
        )
    except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
        print(f"\n=== Failed to collect Compose logs ===\n{error}")


def compose(*arguments: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [*COMPOSE_COMMAND, *arguments],
        cwd=PERCEPTION_ROOT,
        env=COMPOSE_ENVIRONMENT,
        check=True,
        capture_output=True,
        text=True,
        timeout=1800,
    )


def published_address(service: str, container_port: int) -> str:
    address = compose("port", service, str(container_port)).stdout.strip()
    host, separator, port = address.rpartition(":")
    if not separator or not host or not port.isdecimal():
        raise RuntimeError(f"Docker Compose returned an invalid address: {address}")
    return f"{host}:{port}"
