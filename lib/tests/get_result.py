# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Exercise frame access through the session API available to Python callers."""

import asyncio
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager

import numpy as np
import pytest
from cairn import FrameRate, Resolution, StreamConfiguration, StreamFormat
from cairn.perception import (
    BoxDetections,
    FrameContext,
    Perception,
    PerceptionError,
    PerceptionResult,
    PerceptionSession,
    PerceptionWorkflow,
)

PERCEPTION_ENDPOINT = "http://perception-service:50053"
CHANNELS = {"RGB": 3, "BGR": 3, "RGBA": 4, "BGRA": 4, "GRAY": 1}


pytestmark = pytest.mark.e2e


@asynccontextmanager
async def deployed_session() -> AsyncIterator[PerceptionSession]:
    source = StreamConfiguration(
        "gstreamer-test-source",
        7,
        StreamFormat(Resolution(640, 480), "YUY2", FrameRate(30, 1)),
    )
    workflow = PerceptionWorkflow(
        "python-sdk-result-access", source, output_events=False
    )
    stage = workflow.infer("objects", "yolo26n-320")

    service = await Perception.connect(PERCEPTION_ENDPOINT)
    validation = await service.validate(workflow)
    assert validation.valid
    assert not validation.errors
    session = await service.deploy(workflow)
    try:
        assert session.id
        assert session.workflow_name == "python-sdk-result-access"
        assert session.topics.events is None
        resolved = next(item for item in session.stages if item.id == stage.id)
        assert resolved.name == "objects"
        assert resolved.model_id == "yolo26n-320"
        yield session
    finally:
        await session.stop()


def test_get_result_without_frame() -> None:
    async def run() -> None:
        async with (
            deployed_session() as session,
            session.get_result(include_frame=False, timeout=30) as sample,
        ):
            assert sample.result is not None
            assert any(
                isinstance(entry, BoxDetections) for entry in sample.result.entries
            )
            frame_contexts = [
                entry
                for entry in sample.result.entries
                if isinstance(entry, FrameContext)
            ]
            assert frame_contexts
            assert all(entry.schema_major == 1 for entry in frame_contexts)
            assert sample.frame is None
            assert sample.pixel_format is None

        with pytest.raises(PerceptionError):
            async with session.get_result(include_frame=False, timeout=2):
                pytest.fail("a stopped session returned a sample")

    asyncio.run(run())


def test_python_sdk_controls_perception_stages() -> None:
    async def read_result(session: PerceptionSession) -> PerceptionResult:
        async with session.get_result(include_frame=False, timeout=30) as sample:
            assert sample.result is not None
            return sample.result

    async def run() -> None:
        async with deployed_session() as session:
            await read_result(session)

            stage = next(item for item in session.stages if item.name == "objects")
            assert stage.controllable
            assert await session.disable_stage(stage.id) is None
            disabled = await session.get_status()
            assert disabled.disabled_stage_ids == [stage.id]
            for control in (session.disable_stage, session.enable_stage):
                with pytest.raises(PerceptionError):
                    await control("missing-stage")
            assert await session.enable_stage(stage.id) is None
            enabled = await session.get_status()
            assert enabled.disabled_stage_ids == []

            async with asyncio.timeout(30):
                # Drain the sample that could already be queued at the appsink.
                await read_result(session)
                while True:
                    result = await read_result(session)
                    if any(
                        isinstance(entry, BoxDetections) for entry in result.entries
                    ):
                        break

    asyncio.run(run())


def test_get_result_with_frame() -> None:
    async def run() -> None:
        async with (
            deployed_session() as session,
            session.get_result(include_frame=True, timeout=30) as sample,
        ):
            assert sample.result is not None
            assert any(
                isinstance(entry, BoxDetections) for entry in sample.result.entries
            )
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


def test_get_result_frame_slice_survives_session_stop() -> None:
    async def run() -> None:
        async with deployed_session() as session:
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
