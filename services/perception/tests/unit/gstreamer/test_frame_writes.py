# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import pytest

from perception_service.gstreamer.frame_layout import MappedFrame
from perception_service.gstreamer.reply_builder import PreparedReply

pytestmark = pytest.mark.unit

PACKED_PIXELS = b"abcdef"


@pytest.mark.parametrize(
    ("data", "stride"),
    [(PACKED_PIXELS, 3), (b"abc__def", 5)],
    ids=["contiguous", "padded"],
)
def test_mapped_frame_writes_packed_pixels(data: bytes, stride: int) -> None:
    frame = MappedFrame(
        width=1,
        height=2,
        format="RGB",
        data=memoryview(data),
        stride=stride,
        row_bytes=3,
    )
    destination = bytearray(frame.size)

    frame.write_into(memoryview(destination))

    assert destination == PACKED_PIXELS


def test_prepared_reply_writes_prefix_then_pixels() -> None:
    frame = MappedFrame(
        width=1, height=1, format="RGB", data=memoryview(b"abc"), stride=3, row_bytes=3
    )
    reply = PreparedReply(memoryview(b"header"), frame)
    destination = bytearray(reply.size)

    reply.write_into(memoryview(destination))

    assert destination == b"headerabc"


def test_prepared_reply_writes_only_prefix_without_frame() -> None:
    reply = PreparedReply(memoryview(b"header"))
    destination = bytearray(reply.size)

    reply.write_into(memoryview(destination))

    assert destination == b"header"


@pytest.mark.parametrize("size", [2, 4], ids=["too small", "too large"])
def test_prepared_reply_rejects_wrong_destination_size(size: int) -> None:
    reply = PreparedReply(memoryview(b"abc"))

    with pytest.raises(ValueError, match="reply size"):
        reply.write_into(memoryview(bytearray(size)))
