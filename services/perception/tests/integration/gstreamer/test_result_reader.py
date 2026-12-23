# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from concurrent.futures import ThreadPoolExecutor
from time import monotonic
from typing import cast
from unittest.mock import MagicMock

import gi
import pytest

gi.require_version("Gst", "1.0")
gi.require_version("GstApp", "1.0")
from gi.repository import Gst, GstApp

from perception_service.errors import (
    FailedPreconditionError,
    ResourceExhaustedError,
)
from perception_service.gstreamer.errors import PipelineError
from perception_service.gstreamer.result_reader import (
    GstSampleReadStatus,
    ResultReader,
)
from perception_service.gstreamer.runtime import GStreamerRuntime
from perception_service.workflow.stages.inference_result_export import (
    INFERENCE_RESULT_EXPORT_SINK,
    InferenceResultExportStageDefinition,
)
from perception_service.workflow.stages.opk_comm import OPK_RESULT_PROVIDER

from .runtime_test_support import create_runtime

pytestmark = pytest.mark.integration

SOURCE = (
    "appsrc name=source is-live=true format=time "
    'caps="video/x-raw,format=RGB,width=2,height=2,framerate=30/1"'
)
EXPORT = InferenceResultExportStageDefinition().construct()[0]
PROVIDER = f"opkcomm name={OPK_RESULT_PROVIDER} method=none"
PIPELINE = f"{SOURCE} ! {PROVIDER} ! {EXPORT} ! fakesink sync=false async=false"
# Refresh the pixel format in the OPK measurements for every frame.
RESULT_PIPELINE = (
    f"{SOURCE} ! opkperformance update-interval=1 ! {PROVIDER} ! {EXPORT} ! "
    "fakesink sync=false async=false"
)


def get_test_reader(runtime: GStreamerRuntime) -> ResultReader:
    result = runtime._dispatch(
        "get test reader",
        lambda: runtime._pipelines["first"].result_reader,
    )
    assert result is not None
    return result


def get_test_source(runtime: GStreamerRuntime) -> Gst.Element:
    element = runtime._dispatch(
        "get test source",
        lambda: runtime._pipelines["first"].pipeline.get_by_name("source"),
    )
    assert element is not None
    return element


def push_test_frame(
    element: Gst.Element,
    presentation_timestamp_ns: int = 0,
    pixels: bytes = b"abcdef__ABCDEF__",
) -> None:
    buffer = Gst.Buffer.new_allocate(None, len(pixels), None)
    assert buffer is not None
    buffer.fill(0, pixels)
    buffer.pts = presentation_timestamp_ns
    assert element.emit("push-buffer", buffer) == Gst.FlowReturn.OK


def test_named_export_sink_must_be_an_appsink() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("without-export", "videotestsrc ! fakesink")
        with pytest.raises(TypeError, match="must be an AppSink"):
            runtime.start_pipeline(
                "wrong-export",
                f"videotestsrc ! fakesink name={INFERENCE_RESULT_EXPORT_SINK}",
            )
        assert not runtime.has_pipeline("wrong-export")


def test_export_requires_opk_results_action() -> None:
    with create_runtime() as runtime:
        with pytest.raises(PipelineError, match="serialize-results"):
            runtime.start_pipeline(
                "no-action",
                f"{SOURCE} ! identity name={OPK_RESULT_PROVIDER} ! {EXPORT} ! fakesink",
            )
        assert not runtime.has_pipeline("no-action")


def test_pull_sample_returns_available_frame() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        push_test_frame(get_test_source(runtime), 123)

        result = get_test_reader(runtime).pull_sample(Gst.SECOND)

        assert result.status == GstSampleReadStatus.SAMPLE
        assert result.sample is not None
        buffer = result.sample.get_buffer()
        assert buffer is not None and buffer.pts == 123


def test_late_sample_retains_buffer_and_caps_after_stop() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        result_reader = get_test_reader(runtime)
        with ThreadPoolExecutor(max_workers=1) as pool:
            pending = pool.submit(result_reader.pull_sample, Gst.SECOND)
            push_test_frame(get_test_source(runtime), 456)
            result = pending.result(timeout=2)
        runtime.stop_pipeline("first")

        assert result.sample is not None
        buffer = result.sample.get_buffer()
        caps = result.sample.get_caps()
        assert buffer is not None and buffer.pts == 456
        assert caps is not None and "RGB" in caps.to_string()


@pytest.mark.parametrize("invalid", [-1, 1.2, True, Gst.CLOCK_TIME_NONE])
def test_timeout_must_be_finite_nonnegative_integer(invalid: object) -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        result_reader = get_test_reader(runtime)

        assert result_reader.pull_sample(0).status == GstSampleReadStatus.TIMEOUT
        with pytest.raises(ValueError, match="finite nonnegative integer"):
            result_reader.pull_sample(cast(int, invalid))


def test_eos_drains_queued_sample() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        appsrc = get_test_source(runtime)
        push_test_frame(appsrc)
        appsrc.emit("end-of-stream")
        result_reader = get_test_reader(runtime)

        assert (
            result_reader.pull_sample(Gst.SECOND).status == GstSampleReadStatus.SAMPLE
        )
        assert (
            result_reader.pull_sample(Gst.SECOND).status
            == GstSampleReadStatus.END_OF_STREAM
        )


def test_bus_eos_does_not_preempt_late_queued_sample() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        result_reader = get_test_reader(runtime)
        sink = MagicMock()
        sample = Gst.Sample.new(Gst.Buffer.new(), None, None, None)
        queued = iter([None, sample, None])

        def pull_after_bus_eos(_timeout_ns: int) -> Gst.Sample | None:
            if sink.try_pull_sample.call_count == 1:
                runtime._dispatch(
                    "inject test EOS",
                    lambda: runtime._on_bus_message(
                        runtime._pipelines["first"].bus,
                        Gst.Message.new_eos(runtime._pipelines["first"].pipeline),
                        "first",
                    ),
                )
            return next(queued)

        sink.try_pull_sample.side_effect = pull_after_bus_eos
        sink.is_eos.side_effect = [False, True]
        result_reader._sink = cast(GstApp.AppSink, sink)

        assert result_reader.pull_sample(0).status == GstSampleReadStatus.TIMEOUT
        assert result_reader.pull_sample(0).sample is sample
        assert result_reader.pull_sample(0).status == GstSampleReadStatus.END_OF_STREAM


def test_stop_unblocks_pending_pull() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        result_reader = get_test_reader(runtime)
        with ThreadPoolExecutor(max_workers=1) as pool:
            pending = pool.submit(result_reader.pull_sample, 10 * Gst.SECOND)
            deadline = monotonic() + 2
            while not pending.done():
                try:
                    result_reader.pull_sample(0)
                except ResourceExhaustedError:
                    break
                if monotonic() > deadline:
                    pytest.fail("pending read did not start")
            else:
                pytest.fail("pending read ended before stop")

            runtime.stop_pipeline("first")
            with pytest.raises(FailedPreconditionError, match="stopped"):
                pending.result(timeout=2)


def test_redeployment_cannot_revive_old_reader() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        old_reader = get_test_reader(runtime)
        runtime.stop_pipeline("first")
        runtime.start_pipeline("first", PIPELINE)
        push_test_frame(get_test_source(runtime))

        assert (
            get_test_reader(runtime).pull_sample(Gst.SECOND).status
            == GstSampleReadStatus.SAMPLE
        )
        with pytest.raises(FailedPreconditionError, match="stopped"):
            old_reader.pull_sample(0)


def test_bus_error_invalidates_pending_read_within_finite_timeout() -> None:
    with create_runtime() as runtime:
        runtime.start_pipeline("first", PIPELINE)
        result_reader = get_test_reader(runtime)
        message = MagicMock()
        message.type = Gst.MessageType.ERROR
        message.src.get_name.return_value = "source"
        message.parse_error.return_value = (MagicMock(message="source failed"), None)
        with ThreadPoolExecutor(max_workers=1) as pool:
            pending = pool.submit(result_reader.pull_sample, 2 * Gst.SECOND)
            deadline = monotonic() + 1
            while not pending.done():
                try:
                    result_reader.pull_sample(0)
                except ResourceExhaustedError:
                    break
                if monotonic() > deadline:
                    pytest.fail("pending read did not start")
            else:
                pytest.fail("pending read ended before error")

            runtime._dispatch(
                "inject test error",
                lambda: runtime._on_bus_message(
                    runtime._pipelines["first"].bus, message, "first"
                ),
            )

            with pytest.raises(PipelineError, match="source failed"):
                pending.result(timeout=3)
