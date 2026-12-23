# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Build internal inference replies in caller-owned FlatBuffers builders.

Successful replies borrow the caller's builder until the reply context exits.
Each preparation clears the builder before reuse. Error replies use a separate builder.
"""

from collections.abc import Iterator
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass

import flatbuffers
import gi
from loguru import logger

gi.require_version("Gst", "1.0")
from gi.repository import Gst

from perception_service.errors import FailedPreconditionError, ResourceExhaustedError
from perception_service.generated.inference_result.v1 import (
    Frame,
    PerceptionInferenceResult as Reply,
    PixelFormat,
    ReplyStatus,
    SampleInfo,
)
from perception_service.gstreamer.errors import PipelineError
from perception_service.gstreamer.frame_layout import MappedFrame, map_sample
from perception_service.gstreamer.result_reader import (
    GstSampleRead,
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


@dataclass(frozen=True)
class PreparedReply:
    """A finished FlatBuffer prefix and optional pixels borrowed until the mapping closes."""

    prefix: memoryview
    frame: MappedFrame | None = None

    @property
    def size(self) -> int:
        return len(self.prefix) + (self.frame.size if self.frame else 0)

    def write_into(self, destination: memoryview) -> None:
        if len(destination) != self.size:
            raise ValueError("reply size does not match loan")
        destination[: len(self.prefix)] = self.prefix
        if self.frame is not None:
            with destination[len(self.prefix) :] as pixels:
                self.frame.write_into(pixels)


def pull_sample(reader: ResultReader, timeout_ns: int) -> GstSampleRead | int:
    """Select the next sample or return the wire status for a failed read."""
    if not 0 <= timeout_ns < Gst.CLOCK_TIME_NONE:
        return ReplyStatus.ReplyStatus.InvalidRequest
    try:
        result = reader.pull_sample(timeout_ns)
    except ResourceExhaustedError:
        return ReplyStatus.ReplyStatus.ResourceExhausted
    except (FailedPreconditionError, PipelineError):
        return ReplyStatus.ReplyStatus.NotReady
    except MemoryError:
        raise
    except Exception:
        logger.exception("Could not read the sample and serialize OPK results")
        return ReplyStatus.ReplyStatus.InternalError
    if result.status != GstSampleReadStatus.SAMPLE:
        return ReplyStatus.ReplyStatus.NotReady
    return result


@contextmanager
def prepare_reply(
    builder: flatbuffers.Builder,
    selected: GstSampleRead | int,
    *,
    include_frame: bool,
    max_reply_bytes: int,
) -> Iterator[PreparedReply]:
    """Borrow pixels only while the caller fills the loan."""
    builder.Clear()
    if isinstance(selected, int):
        yield serialize_error_reply(selected)
        return

    sample = selected.sample
    buffer = sample.get_buffer() if sample is not None else None
    packet = selected.opk_result_packet
    if sample is None or buffer is None:
        yield serialize_error_reply(ReplyStatus.ReplyStatus.InternalError)
        return
    if packet is None:
        yield serialize_error_reply(ReplyStatus.ReplyStatus.ResultsUnavailable)
        return
    remaining = max_reply_bytes - packet.get_size()
    if remaining < 0:
        yield serialize_error_reply(ReplyStatus.ReplyStatus.ResourceExhausted)
        return
    data = packet.get_data()
    if not data:
        yield serialize_error_reply(ReplyStatus.ReplyStatus.InternalError)
        return

    pts = buffer.pts if buffer.pts != Gst.CLOCK_TIME_NONE else None
    with ExitStack() as stack:
        frame = None
        try:
            if include_frame:
                frame = stack.enter_context(
                    map_sample(sample, max_packed_frame_bytes=remaining)
                )
            reply = _build_success_reply(builder, pts, data, frame)
            if reply.size > max_reply_bytes:
                raise ResourceExhaustedError(
                    "serialized result exceeds response capacity"
                )
        except MemoryError:
            raise
        except (ResourceExhaustedError, flatbuffers.builder.BuilderSizeError) as exc:
            logger.error("Result reply too large: {}", exc)
            reply = serialize_error_reply(ReplyStatus.ReplyStatus.ResourceExhausted)
        except ValueError:
            if include_frame and frame is None:
                reply = serialize_error_reply(ReplyStatus.ReplyStatus.UnsupportedFrame)
            else:
                logger.exception("Invalid result serialization")
                reply = serialize_error_reply(ReplyStatus.ReplyStatus.InternalError)
        except Exception:
            logger.exception("Could not prepare the selected sample")
            reply = serialize_error_reply(ReplyStatus.ReplyStatus.InternalError)

        yield reply


def _build_success_reply(
    builder: flatbuffers.Builder,
    presentation_time_ns: int | None,
    packet: bytes,
    mapped_frame: MappedFrame | None,
) -> PreparedReply:
    frame_table_offset = None
    if mapped_frame is not None:
        # Build backwards: the vector length ends the prefix, its bytes follow in the loan.
        if builder.Offset():
            raise ValueError("the pixel vector must be built first")
        builder.PrependUint32(mapped_frame.size)
        pixel_vector_offset = builder.Offset()
        Frame.FrameStart(builder)
        Frame.FrameAddFormat(builder, _PIXEL_FORMATS[mapped_frame.format])
        Frame.FrameAddWidth(builder, mapped_frame.width)
        Frame.FrameAddHeight(builder, mapped_frame.height)
        Frame.FrameAddData(builder, pixel_vector_offset)
        frame_table_offset = Frame.FrameEnd(builder)

    packet_offset = builder.CreateByteVector(packet)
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
    builder.Finish(Reply.PerceptionInferenceResultEnd(builder))
    return PreparedReply(memoryview(builder.Bytes)[builder.Head() :], mapped_frame)


def serialize_error_reply(reply_status: int) -> PreparedReply:
    builder = flatbuffers.Builder(0)
    Reply.PerceptionInferenceResultStart(builder)
    Reply.PerceptionInferenceResultAddStatus(builder, reply_status)
    builder.Finish(Reply.PerceptionInferenceResultEnd(builder))
    return PreparedReply(memoryview(builder.Bytes)[builder.Head() :])
