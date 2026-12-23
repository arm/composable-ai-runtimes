# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from typing import cast

import gi

gi.require_version("Gst", "1.0")
gi.require_version("GstVideo", "1.0")
from gi.repository import Gst, GstVideo

from perception_service.errors import ResourceExhaustedError

_CHANNELS_PER_PIXEL = {"BGRA": 4, "RGBA": 4, "RGB": 3, "BGR": 3, "GRAY8": 1}


@dataclass(frozen=True)
class MappedFrame:
    width: int
    height: int
    format: str
    data: memoryview
    stride: int
    row_bytes: int

    @property
    def size(self) -> int:
        return self.row_bytes * self.height

    def write_into(self, destination: memoryview) -> None:
        if self.stride == self.row_bytes:
            destination[:] = self.data
            return
        for row in range(self.height):
            start = row * self.stride
            destination[row * self.row_bytes : (row + 1) * self.row_bytes] = self.data[
                start : start + self.row_bytes
            ]


@contextmanager
def map_sample(
    sample: Gst.Sample, *, max_packed_frame_bytes: int | None = None
) -> Iterator[MappedFrame]:
    caps = sample.get_caps()
    buffer = sample.get_buffer()
    if caps is None or buffer is None:
        raise ValueError("sample has no video caps or buffer")

    try:
        # PyGObject raises TypeError for NULL constructors despite the nullable stub.
        info = cast(GstVideo.VideoInfo, GstVideo.VideoInfo.new_from_caps(caps))
    except TypeError as error:
        raise ValueError("sample has invalid video caps") from error

    format_name = info.finfo.name
    channels = _CHANNELS_PER_PIXEL.get(format_name)
    if channels is None:
        raise ValueError(f"unsupported packed video format: {format_name}")

    if info.width <= 0 or info.height <= 0:
        raise ValueError(f"invalid video dimensions: {info.width}x{info.height}")
    row_bytes = info.width * channels
    if (
        max_packed_frame_bytes is not None
        and row_bytes * info.height > max_packed_frame_bytes
    ):
        raise ResourceExhaustedError("packed frame exceeds response capacity")

    stride, offset, last_row_end = _validate_and_parse_buffer_layout(
        info, buffer, row_bytes
    )
    with _mapped_video_frame(info, buffer) as frame:
        if frame.info.stride[0] != stride:
            raise ValueError("mapped video frame stride disagrees with buffer stride")

    with _mapped_video_buffer(buffer) as mapped:
        data = mapped.data
        if not isinstance(data, memoryview) or not data.readonly:
            raise ValueError("borrowed read-only Gst mapping is unavailable")
        if last_row_end > len(data):
            raise ValueError(
                f"video plane exceeds mapped buffer: needs {last_row_end} bytes, has {len(data)}"
            )

        with data[offset:last_row_end] as plane:
            yield MappedFrame(
                info.width, info.height, format_name, plane, stride, row_bytes
            )


@contextmanager
def _mapped_video_frame(
    info: GstVideo.VideoInfo, buffer: Gst.Buffer
) -> Iterator[GstVideo.VideoFrame]:
    ok, frame = GstVideo.VideoFrame.map(info, buffer, Gst.MapFlags.READ)
    if not ok:
        raise ValueError("cannot map video frame")
    try:
        yield frame
    finally:
        frame.unmap()


@contextmanager
def _mapped_video_buffer(buffer: Gst.Buffer) -> Iterator[Gst.MapInfo]:
    ok, mapped = buffer.map(Gst.MapFlags.READ)
    if not ok:
        raise ValueError("cannot map video buffer")
    try:
        yield mapped
    finally:
        buffer.unmap(mapped)


def _validate_and_parse_buffer_layout(
    info: GstVideo.VideoInfo, buffer: Gst.Buffer, row_bytes: int
) -> tuple[int, int, int]:
    if info.interlace_mode != GstVideo.VideoInterlaceMode.PROGRESSIVE:
        raise ValueError("interlaced video is unsupported")
    if buffer.n_memory() != 1:
        raise ValueError("multi-memory video is unsupported")

    stride, offset = _video_plane_layout(GstVideo.buffer_get_video_meta(buffer), info)
    if stride < row_bytes:
        raise ValueError(
            f"unsupported video plane stride {stride} (row needs {row_bytes} bytes)"
        )
    last_row_end = offset + (info.height - 1) * stride + row_bytes
    if last_row_end > buffer.get_size():
        raise ValueError(
            f"video plane exceeds buffer: needs {last_row_end} bytes, has {buffer.get_size()}"
        )
    return stride, offset, last_row_end


def _video_plane_layout(
    meta: GstVideo.VideoMeta | None,
    info: GstVideo.VideoInfo,
) -> tuple[int, int]:
    if meta is None:
        return info.stride[0], info.offset[0]

    if meta.flags & (
        GstVideo.VideoFrameFlags.INTERLACED | GstVideo.VideoFrameFlags.ONEFIELD
    ):
        raise ValueError("interlaced video metadata is unsupported")
    if (
        meta.width != info.width
        or meta.height != info.height
        or meta.format != info.finfo.format
        or meta.n_planes != 1
    ):
        raise ValueError("video metadata disagrees with sample caps")
    return meta.stride[0], meta.offset[0]
