# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from unittest.mock import Mock

import flatbuffers
import gi
import pytest

gi.require_version("Gst", "1.0")
from gi.repository import Gst

from perception_service.generated.inference_result.v1.PerceptionInferenceResult import (
    PerceptionInferenceResult,
)
from perception_service.generated.inference_result.v1.PixelFormat import PixelFormat
from perception_service.generated.inference_result.v1.ReplyStatus import ReplyStatus
from perception_service.errors import FailedPreconditionError, ResourceExhaustedError
from perception_service.gstreamer.reply_builder import (
    build_perception_result_reply_from_gst_sample,
    pull_gst_sample_and_build_perception_result_reply,
)
from perception_service.gstreamer.result_reader import (
    GstSampleRead,
    GstSampleReadStatus,
)

from .test_frame_layout import sample_with_layout
from .test_result_reader import (
    PIPELINE,
    get_test_reader,
    get_test_source,
)
from .runtime_test_support import create_runtime

pytestmark = pytest.mark.integration


def finish_and_read_reply(
    builder: flatbuffers.Builder, offset: int
) -> PerceptionInferenceResult:
    assert not builder.finished
    builder.Finish(offset)
    return PerceptionInferenceResult.GetRootAs(builder.Output())


@pytest.mark.parametrize(
    ("gst_format", "wire_format", "pixels"),
    [
        ("BGRA", PixelFormat.BGRA8, bytes([1, 2, 3, 4, 5, 6, 7, 8])),
        ("RGBA", PixelFormat.RGBA8, bytes([3, 2, 1, 40, 7, 6, 5, 80])),
        ("RGB", PixelFormat.RGB8, bytes([1, 2, 3, 4, 5, 6])),
        ("BGR", PixelFormat.BGR8, bytes([3, 2, 1, 6, 5, 4])),
        ("GRAY8", PixelFormat.Gray8, bytes([17, 99])),
    ],
)
def test_selected_frame_has_exact_format_and_pixels(
    gst_format: str, wire_format: int, pixels: bytes
) -> None:
    sample = sample_with_layout(
        gst_format, pixels, width=2, height=1, stride=len(pixels)
    )
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=True),
    )

    frame = reply.Frame()
    assert frame is not None
    assert (
        frame.Format(),
        frame.Width(),
        frame.Height(),
        bytes(frame.Data(i) for i in range(frame.DataLength())),
    ) == (wire_format, 2, 1, pixels)


@pytest.mark.parametrize("pts", [0, Gst.CLOCK_TIME_NONE])
def test_timing_only_preserves_zero_and_missing_pts(pts: int) -> None:
    sample = sample_with_layout("RGB", b"abcdef", width=2, height=1, stride=6)
    buffer = sample.get_buffer()
    assert buffer is not None
    writable = buffer.copy_deep()
    assert writable is not None
    writable.pts = pts
    sample = Gst.Sample.new(writable, sample.get_caps(), None, None)
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=False),
    )

    sample_info = reply.Sample()
    assert sample_info is not None and sample_info.PtsNs() == (
        None if pts == Gst.CLOCK_TIME_NONE else pts
    )
    assert reply.Frame() is None and reply.OpkResultPacketIsNone()


def test_timing_only_ignores_unsupported_caps_and_never_packs(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    sample = sample_with_layout("RGB", b"abcdef", width=2, height=1)
    buffer = sample.get_buffer()
    assert buffer is not None
    writable = buffer.copy_deep()
    assert writable is not None
    writable.pts = 42
    sample = Gst.Sample.new(
        writable, Gst.Caps.from_string("application/x-test"), None, None
    )
    monkeypatch.setattr(
        "perception_service.gstreamer.reply_builder.pack_sample",
        lambda *_args, **_kwargs: pytest.fail("packed timing-only sample"),
    )
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=False),
    )
    sample_info = reply.Sample()
    assert sample_info is not None and sample_info.PtsNs() == 42
    assert reply.Frame() is None


@pytest.mark.parametrize(
    "status", [GstSampleReadStatus.TIMEOUT, GstSampleReadStatus.END_OF_STREAM]
)
def test_no_sample_has_no_payload(status: GstSampleReadStatus) -> None:
    reader = Mock(pull_sample=Mock(return_value=GstSampleRead(status)))
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        pull_gst_sample_and_build_perception_result_reply(
            builder, reader, 0, include_frame=False
        ),
    )
    assert reply.Status() == ReplyStatus.NotReady
    assert reply.Sample() is None and reply.Frame() is None
    assert reply.OpkResultPacketIsNone()


@pytest.mark.parametrize(
    ("failure", "status"),
    [
        (FailedPreconditionError("stopped"), ReplyStatus.NotReady),
        (ResourceExhaustedError("busy"), ReplyStatus.ResourceExhausted),
        (RuntimeError("unexpected"), ReplyStatus.InternalError),
    ],
)
def test_reader_failure_status(failure: Exception, status: int) -> None:
    reader = Mock(pull_sample=Mock(side_effect=failure))
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        pull_gst_sample_and_build_perception_result_reply(
            builder, reader, 0, include_frame=False
        ),
    )
    assert reply.Status() == status
    assert reply.Sample() is None and reply.Frame() is None


def test_unsupported_layout() -> None:
    sample = sample_with_layout("RGB", b"abc", width=2, height=1)
    builder = flatbuffers.Builder(0)
    reply = finish_and_read_reply(
        builder,
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=True),
    )
    assert reply.Status() == ReplyStatus.UnsupportedFrame and reply.Sample() is None


def test_flatbuffers_capacity_failure_propagates(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    sample = sample_with_layout("GRAY8", bytes(127), width=127, height=1, stride=127)
    monkeypatch.setattr(flatbuffers.Builder, "MAX_BUFFER_SIZE", 64)
    builder = flatbuffers.Builder(0)
    with pytest.raises(flatbuffers.builder.BuilderSizeError):
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=True)
    assert not builder.finished


def test_post_write_failure_propagates(monkeypatch: pytest.MonkeyPatch) -> None:
    sample = sample_with_layout("RGB", b"abcdef", width=2, height=1, stride=6)
    builder = flatbuffers.Builder(0)

    def fail(*_args: object) -> None:
        raise RuntimeError("builder failed")

    monkeypatch.setattr(
        "perception_service.gstreamer.reply_builder.Frame.FrameAddData", fail
    )
    with pytest.raises(RuntimeError, match="builder failed"):
        build_perception_result_reply_from_gst_sample(builder, sample, include_frame=True)
    assert builder.Offset() > 0 and not builder.finished


@pytest.mark.parametrize("include_frame", [False, True])
def test_native_reader_to_reply(include_frame: bool) -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        buffer = Gst.Buffer.new_allocate(None, 16, None)
        assert buffer is not None
        buffer.fill(0, b"abcdef__ABCDEF__")
        buffer.pts = 123
        assert get_test_source(runtime).emit("push-buffer", buffer) == Gst.FlowReturn.OK
        builder = flatbuffers.Builder(0)
        reply = finish_and_read_reply(
            builder,
            pull_gst_sample_and_build_perception_result_reply(
                builder,
                get_test_reader(runtime),
                frame_wait_timeout_ns=Gst.SECOND,
                include_frame=include_frame,
            ),
        )
        sample_info = reply.Sample()
        assert reply.Status() == ReplyStatus.Ok and sample_info is not None
        assert sample_info.PtsNs() == 123
        assert (reply.Frame() is not None) == include_frame
