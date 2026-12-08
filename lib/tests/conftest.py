# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from pathlib import Path

import pytest


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_makereport(item: pytest.Item):
    outcome = yield
    report = outcome.get_result()
    if report.when == "call":
        item._cairn_test_call_failed = report.failed


def pytest_addoption(parser: pytest.Parser) -> None:
    parser.addoption("--opk-sdk-v1", action="store_true")


def pytest_ignore_collect(collection_path: Path, config: pytest.Config) -> bool | None:
    if collection_path.name == "test_perception_result_sdk_v1.py":
        return not config.getoption("--opk-sdk-v1")
    return None
