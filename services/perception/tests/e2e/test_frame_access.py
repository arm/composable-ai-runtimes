# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import subprocess
from collections.abc import Callable

import pytest


@pytest.mark.e2e
@pytest.mark.parametrize("e2e_grpc_address", ["frame-access"], indirect=True)
def test_frame_access(
    e2e_grpc_address: str,
    e2e_compose_command: Callable[..., subprocess.CompletedProcess[str]],
) -> None:
    try:
        e2e_compose_command("build", "frame-client")
        result = e2e_compose_command("run", "--rm", "--no-deps", "-T", "frame-client")
        print(result.stdout)
    except subprocess.CalledProcessError as error:
        pytest.fail(f"{error.stdout}\n{error.stderr}")
