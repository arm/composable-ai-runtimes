# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import subprocess
from collections.abc import Callable

import pytest

JPEG_TESTS = "e2e(frame_source='jpeg')"


@pytest.mark.e2e
@pytest.mark.parametrize(
    ("e2e_grpc_address", "selection"),
    [("red", f"not {JPEG_TESTS}"), ("jpeg", JPEG_TESTS)],
    indirect=["e2e_grpc_address"],
)
def test_frame_access(
    e2e_grpc_address: str,
    selection: str,
    e2e_compose_command: Callable[..., subprocess.CompletedProcess[str]],
) -> None:
    try:
        e2e_compose_command("build", "frame-client")
        result = e2e_compose_command(
            "run",
            "--rm",
            "--no-deps",
            "-T",
            "frame-client",
            "-m",
            selection,
            "tests/e2e/frame_access.py",
        )
        print(result.stdout)
    except subprocess.CalledProcessError as error:
        pytest.fail(f"{error.stdout}\n{error.stderr}")
