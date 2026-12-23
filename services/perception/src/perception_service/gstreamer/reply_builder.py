# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Build internal inference replies in caller-owned FlatBuffers builders.

Callers must discard a builder if serialization raises.
"""

import flatbuffers
import gi
from loguru import logger

gi.require_version("Gst", "1.0")
from gi.repository import GLib, Gst

from perception_service.errors import FailedPreconditionError, ResourceExhaustedError
from perception_service.generated.inference_result.v1 import (
    Frame,
    PerceptionInferenceResult as Reply,
    PixelFormat,
    ReplyStatus,
    SampleInfo,
)
from perception_service.gstreamer.errors import PipelineError
from perception_service.gstreamer.frame_layout import PackedFrame, pack_sample
from perception_service.gstreamer.result_reader import (
    GstSampleReadStatus,
    ResultReader,
)

_PIXEL_FORMATS = {
    "BGRA": PixelFormat.PixelFormat.BGRA8,
    "RGBA": PixelFormat.PixelFormat.RGBA8,
    "RGB": PixelFormat.PixelFormat.RGB8,
    "BGR": PixelFormat.PixelFormat.BGR8,
    "GRAY8": PixelFormat.PixelFormat.Gray8,
}


def build_perception_result_reply_from_gst_sample(
    builder: flatbuffers.Builder,
    gst_sample: Gst.Sample,
    opk_result_packet: GLib.Bytes | None,
    *,
    include_frame: bool,
    max_payload_bytes: int | None = None,
) -> int:
    gst_buffer = gst_sample.get_buffer()
    if gst_buffer is None:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InternalError)
    if opk_result_packet is None:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.ResultsUnavailable)
    if max_payload_bytes is not None:
        max_payload_bytes -= opk_result_packet.get_size()
        if max_payload_bytes < 0:
            return _build_error_reply(
                builder, ReplyStatus.ReplyStatus.ResourceExhausted
            )
    packet = opk_result_packet.get_data()
    if not packet:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InternalError)
    presentation_time_ns = gst_buffer.pts
    if presentation_time_ns == Gst.CLOCK_TIME_NONE:
        presentation_time_ns = None

    packed_frame = None
    try:
        if include_frame:
            packed_frame = pack_sample(
                gst_sample, max_packed_frame_bytes=max_payload_bytes
            )
    except ResourceExhaustedError:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.ResourceExhausted)
    except ValueError:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.UnsupportedFrame)
    except MemoryError:
        raise
    except Exception:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InternalError)
    return _build_success_reply(builder, presentation_time_ns, packet, packed_frame)


def pull_gst_sample_and_build_perception_result_reply(
    builder: flatbuffers.Builder,
    result_reader: ResultReader,
    frame_wait_timeout_ns: int,
    *,
    include_frame: bool,
    max_payload_bytes: int | None = None,
) -> int:
    """Select a real sample with the timed reader, then build its reply."""
    if not 0 <= frame_wait_timeout_ns < Gst.CLOCK_TIME_NONE:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InvalidRequest)
    try:
        sample_read = result_reader.pull_sample(frame_wait_timeout_ns)
    except ResourceExhaustedError:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.ResourceExhausted)
    except (FailedPreconditionError, PipelineError):
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.NotReady)
    except MemoryError:
        raise
    except Exception:
        logger.exception("Could not read the sample and serialize OPK results")
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InternalError)
    if sample_read.status != GstSampleReadStatus.SAMPLE:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.NotReady)
    if sample_read.sample is None:
        return _build_error_reply(builder, ReplyStatus.ReplyStatus.InternalError)
    return build_perception_result_reply_from_gst_sample(
        builder,
        sample_read.sample,
        sample_read.opk_result_packet,
        include_frame=include_frame,
        max_payload_bytes=max_payload_bytes,
    )


def _build_success_reply(
    builder: flatbuffers.Builder,
    presentation_time_ns: int | None,
    packet: bytes,
    packed_frame: PackedFrame | None,
) -> int:
    packet_offset = builder.CreateByteVector(packet)
    frame_table_offset = None
    if packed_frame is not None:
        pixel_vector_offset = builder.CreateByteVector(packed_frame.pixels)
        Frame.FrameStart(builder)
        Frame.FrameAddFormat(builder, _PIXEL_FORMATS[packed_frame.format])
        Frame.FrameAddWidth(builder, packed_frame.width)
        Frame.FrameAddHeight(builder, packed_frame.height)
        Frame.FrameAddData(builder, pixel_vector_offset)
        frame_table_offset = Frame.FrameEnd(builder)

    SampleInfo.SampleInfoStart(builder)
    if presentation_time_ns is not None:
        SampleInfo.SampleInfoAddPtsNs(builder, presentation_time_ns)
    sample_info_offset = SampleInfo.SampleInfoEnd(builder)

    Reply.PerceptionInferenceResultStart(builder)
    Reply.PerceptionInferenceResultAddStatus(builder, ReplyStatus.ReplyStatus.Ok)
    Reply.PerceptionInferenceResultAddSample(builder, sample_info_offset)
    Reply.PerceptionInferenceResultAddOpkResultPacket(builder, packet_offset)
    if frame_table_offset is not None:
        Reply.PerceptionInferenceResultAddFrame(builder, frame_table_offset)
    return Reply.PerceptionInferenceResultEnd(builder)


def serialize_error_reply(reply_status: int) -> memoryview:
    builder = flatbuffers.Builder(0)
    builder.Finish(_build_error_reply(builder, reply_status))
    return memoryview(builder.Bytes)[builder.Head() :]


def _build_error_reply(builder: flatbuffers.Builder, reply_status: int) -> int:
    Reply.PerceptionInferenceResultStart(builder)
    Reply.PerceptionInferenceResultAddStatus(builder, reply_status)
    return Reply.PerceptionInferenceResultEnd(builder)
