# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Exercise frame access through the session API available to Python callers."""

import asyncio
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager

import numpy as np
import pytest
import test_e2e_perception_workflow
from cairn import FrameRate, Resolution, StreamConfiguration, StreamFormat
from cairn.perception import (
    BoxDetections,
    Perception,
    PerceptionSession,
    PerceptionWorkflow,
)

perception_stack = test_e2e_perception_workflow.perception_stack
CHANNELS = {"RGB": 3, "BGR": 3, "RGBA": 4, "BGRA": 4, "GRAY": 1}


pytestmark = pytest.mark.e2e


@asynccontextmanager
async def deployed_session(endpoint: str) -> AsyncIterator[PerceptionSession]:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow(
        "python-sdk-result-access", source, output_events=False
    )
    workflow.infer("objects", "yolo26n-320")

    service = await Perception.connect(endpoint)
    session = await service.deploy(workflow)
    try:
        yield session
    finally:
        await session.stop()


def test_get_result_without_frame(perception_stack: tuple[str, str]) -> None:
    endpoint, _ = perception_stack

    async def run() -> None:
        async with (
            deployed_session(endpoint) as session,
            session.get_result(include_frame=False, timeout=30) as sample,
        ):
            assert sample.result is not None
            assert any(isinstance(entry, BoxDetections) for entry in sample.result.entries)
            assert sample.frame is None
            assert sample.pixel_format is None

    asyncio.run(run())


def test_get_result_with_frame(perception_stack: tuple[str, str]) -> None:
    endpoint, _ = perception_stack

    async def run() -> None:
        async with (
            deployed_session(endpoint) as session,
            session.get_result(include_frame=True, timeout=30) as sample,
        ):
            assert sample.result is not None
            assert any(isinstance(entry, BoxDetections) for entry in sample.result.entries)
            frame = sample.frame
            assert isinstance(frame, np.ndarray)
            assert frame.dtype == np.uint8
            assert frame.ndim == 3
            height, width, channels = frame.shape
            assert height > 0 and width > 0
            assert sample.pixel_format in CHANNELS
            assert channels == CHANNELS[sample.pixel_format]
            assert not frame.flags.writeable

    asyncio.run(run())


def test_get_result_frame_slice_survives_session_stop(
    perception_stack: tuple[str, str],
) -> None:
    endpoint, _ = perception_stack

    async def run() -> None:
        async with deployed_session(endpoint) as session:
            async with session.get_result(timeout=30) as sample:
                frame = sample.frame
                pixel_format = sample.pixel_format
                assert pixel_format in CHANNELS
                view = frame[:, :1, :]
                copied = frame.copy()
                del frame

            assert sample.frame is None
            assert sample.pixel_format == pixel_format

        np.testing.assert_array_equal(view, copied[:, :1, :])
        copied[0, 0, 0] ^= 1
        assert view[0, 0, 0] != copied[0, 0, 0]

    asyncio.run(run())
