# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from collections.abc import Callable
from types import SimpleNamespace

import gi
import pytest

gi.require_version("Gst", "1.0")
gi.require_version("GstVideo", "1.0")
from gi.repository import Gst, GstVideo

from perception_service.gstreamer.frame_layout import map_sample

pytestmark = pytest.mark.integration

PACKED_PIXELS = b"abcdefABCDEF"

Gst.init(None)


@pytest.fixture
def make_caps() -> Callable[[str], Gst.Caps]:
    def create(description: str) -> Gst.Caps:
        caps = Gst.Caps.from_string(description)
        if caps is None:
            pytest.fail(f"Invalid test caps: {description}")
        return caps

    return create


def sample_with_layout(
    format_name: str,
    pixels: bytes,
    *,
    width: int = 2,
    height: int = 2,
    offset: int = 0,
    stride: int | None = None,
    flags: GstVideo.VideoFrameFlags = GstVideo.VideoFrameFlags.NONE,
) -> Gst.Sample:
    caps = Gst.Caps.from_string(
        f"video/x-raw,format={format_name},width={width},height={height},framerate=30/1"
    )
    assert caps is not None
    buffer = Gst.Buffer.new_allocate(None, len(pixels), None)
    assert buffer is not None
    buffer.fill(0, pixels)
    if stride is not None:
        GstVideo.buffer_add_video_meta_full(
            buffer,
            flags,
            GstVideo.VideoFormat.from_string(format_name),
            width,
            height,
            1,
            [offset, 0, 0, 0],
            [stride, 0, 0, 0],
        )
    return Gst.Sample.new(buffer, caps, None, None)


def packed_pixels(sample: Gst.Sample) -> bytearray:
    with map_sample(sample) as frame:
        pixels = bytearray(frame.size)
        frame.write_into(memoryview(pixels))
    return pixels


def test_packs_a_selected_sample() -> None:
    sample = sample_with_layout("RGB", b"abcdef", width=2, height=1, stride=6)

    with map_sample(sample) as frame:
        assert (frame.width, frame.height, frame.format) == (2, 1, "RGB")
        assert frame.data == b"abcdef"


@pytest.mark.parametrize(
    ("format_name", "pixels"),
    [
        ("BGRA", bytes([1, 2, 3, 4, 5, 6, 7, 8])),
        ("RGBA", bytes([3, 2, 1, 40, 7, 6, 5, 80])),
        ("RGB", bytes([1, 2, 3, 4, 5, 6])),
        ("BGR", bytes([3, 2, 1, 6, 5, 4])),
        ("GRAY8", bytes([17, 99])),
    ],
)
def test_preserves_channel_order(format_name: str, pixels: bytes) -> None:
    sample = sample_with_layout(
        format_name, pixels, width=2, height=1, stride=len(pixels)
    )

    assert packed_pixels(sample) == pixels


def test_borrowed_view_expires_when_mapping_closes() -> None:
    sample = sample_with_layout("RGB", b"abcdef", width=2, height=1, stride=6)
    with map_sample(sample) as frame:
        view = frame.data
        assert view.nbytes == 6

    with pytest.raises(ValueError):
        _ = view.nbytes


@pytest.mark.parametrize(
    ("stride", "offset", "pixels"),
    [
        (6, 3, b"___abcdefABCDEF__"),
        (8, 0, b"abcdef__ABCDEF"),
        (8, 3, b"___abcdef__ABCDEF"),
    ],
)
def test_packs_rows_without_requiring_trailing_padding(
    stride: int, offset: int, pixels: bytes
) -> None:
    sample = sample_with_layout("RGB", pixels, stride=stride, offset=offset)
    assert packed_pixels(sample) == PACKED_PIXELS


@pytest.mark.parametrize(
    ("stride", "offset", "message"),
    [(5, 0, "stride"), (-6, 6, "stride"), (8, 20, "exceeds")],
)
def test_rejects_invalid_plane_bounds_without_unsafe_native_metadata(
    stride: int, offset: int, message: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    invalid_meta = SimpleNamespace(
        width=2,
        height=2,
        format=GstVideo.VideoFormat.RGB,
        n_planes=1,
        flags=GstVideo.VideoFrameFlags.NONE,
        stride=[stride],
        offset=[offset],
    )
    monkeypatch.setattr(GstVideo, "buffer_get_video_meta", lambda *_: invalid_meta)
    monkeypatch.setattr(
        GstVideo.VideoFrame, "map", lambda *_: pytest.fail("mapped invalid layout")
    )
    sample = sample_with_layout("RGB", b"abcdef__ABCDEF__", stride=8)

    with pytest.raises(ValueError, match=message):
        packed_pixels(sample)


def test_rejects_interlaced_video() -> None:
    sample = sample_with_layout(
        "RGB", b"abcdefABCDEF", stride=6, flags=GstVideo.VideoFrameFlags.INTERLACED
    )
    with pytest.raises(ValueError, match="interlaced"):
        packed_pixels(sample)


def test_rejects_multi_memory_video(make_caps: Callable[[str], Gst.Caps]) -> None:
    buffer = Gst.Buffer.new()
    for _ in range(2):
        memory = Gst.Memory.new_wrapped(Gst.MemoryFlags.READONLY, b"abcdef", 6, 0, None)
        assert memory is not None
        buffer.append_memory(memory)
    caps = make_caps("video/x-raw,format=RGB,width=2,height=2,framerate=30/1")
    sample = Gst.Sample.new(buffer, caps, None, None)

    with pytest.raises(ValueError, match="multi-memory"):
        packed_pixels(sample)


def test_rejects_unsupported_format() -> None:
    sample = sample_with_layout("I420", b"012345678901", stride=2)
    with pytest.raises(ValueError, match="unsupported"):
        packed_pixels(sample)


def test_rejects_missing_caps() -> None:
    with pytest.raises(ValueError, match="caps"):
        packed_pixels(Gst.Sample.new(Gst.Buffer.new(), None, None, None))


def test_rejects_invalid_video_caps(make_caps: Callable[[str], Gst.Caps]) -> None:
    caps = make_caps("video/x-raw,format=RGB,width=2,framerate=30/1")
    with pytest.raises(ValueError, match="sample has invalid video caps") as error:
        packed_pixels(Gst.Sample.new(Gst.Buffer.new(), caps, None, None))
    assert isinstance(error.value.__cause__, TypeError)


def test_caps_only_layout_uses_video_info_stride(
    make_caps: Callable[[str], Gst.Caps],
) -> None:
    caps = make_caps("video/x-raw,format=RGB,width=2,height=2,framerate=30/1")
    info = GstVideo.VideoInfo.new_from_caps(caps)
    assert info is not None
    buffer = Gst.Buffer.new_allocate(None, info.size, None)
    assert buffer is not None
    buffer.fill(0, b"abcdef__ABCDEF__")
    assert packed_pixels(Gst.Sample.new(buffer, caps, None, None)) == b"abcdefABCDEF"


def test_failed_second_map_releases_video_frame(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    frame_unmaps = []
    buffer_unmaps = []
    original_unmap = GstVideo.VideoFrame.unmap

    def unmap(frame: GstVideo.VideoFrame) -> None:
        frame_unmaps.append(frame)
        original_unmap(frame)

    monkeypatch.setattr(GstVideo.VideoFrame, "unmap", unmap)
    monkeypatch.setattr(Gst.Buffer, "map", lambda *_: Gst.MapInfo())
    monkeypatch.setattr(Gst.Buffer, "unmap", lambda *_: buffer_unmaps.append(True))
    sample = sample_with_layout("RGB", b"abcdefABCDEF", stride=6)

    with pytest.raises(ValueError, match="cannot map video buffer"):
        packed_pixels(sample)
    assert len(frame_unmaps) == 1 and not buffer_unmaps


def test_copied_map_representation_is_rejected_and_unmapped(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    original_map = Gst.Buffer.map
    original_unmap = Gst.Buffer.unmap
    unmapped = []

    def copied_map(
        buffer: Gst.Buffer, flags: Gst.MapFlags
    ) -> tuple[bool, SimpleNamespace]:
        native = original_map(buffer, flags)
        assert native.data is not None
        return True, SimpleNamespace(data=bytes(native.data), native=native)

    def unmap(buffer: Gst.Buffer, mapped: SimpleNamespace) -> None:
        unmapped.append(mapped)
        original_unmap(buffer, mapped.native)

    monkeypatch.setattr(Gst.Buffer, "map", copied_map)
    monkeypatch.setattr(Gst.Buffer, "unmap", unmap)
    sample = sample_with_layout("RGB", b"abcdefABCDEF", stride=6)

    with pytest.raises(ValueError, match="borrowed read-only"):
        packed_pixels(sample)
    assert len(unmapped) == 1
