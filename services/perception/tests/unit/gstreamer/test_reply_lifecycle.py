# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from typing import NamedTuple
from unittest.mock import MagicMock, Mock

import pytest

from perception_service.gstreamer import result_server
from perception_service.gstreamer.reply_builder import PreparedReply
from perception_service.gstreamer.result_server import PerceptionResultEndpoint

pytestmark = pytest.mark.unit


class FrameReply(NamedTuple):
    endpoint: PerceptionResultEndpoint
    active_request: Mock
    response_loan: Mock
    mapped_reply: MagicMock
    prepared_reply: Mock


@pytest.fixture
def frame_reply(monkeypatch: pytest.MonkeyPatch) -> FrameReply:
    monkeypatch.setattr(result_server, "Thread", Mock())
    monkeypatch.setattr(result_server, "_create_server", Mock())
    endpoint = PerceptionResultEndpoint(Mock(), "camera", Mock(), Mock())

    prepared_reply = Mock(spec=PreparedReply, size=3)
    mapped_reply = MagicMock()
    mapped_reply.__enter__.return_value = prepared_reply
    monkeypatch.setattr(endpoint, "_build_reply", Mock(return_value=mapped_reply))

    active_request = Mock(is_connected=True)
    response_loan = active_request.loan_slice_uninit.return_value
    response_loan.payload.return_value.as_memory_view.return_value = memoryview(
        bytearray(3)
    )
    return FrameReply(
        endpoint, active_request, response_loan, mapped_reply, prepared_reply
    )


def test_copy_failure_discards_loan(frame_reply: FrameReply) -> None:
    frame_reply.prepared_reply.write_into.side_effect = RuntimeError("copy failed")

    with pytest.raises(RuntimeError, match="copy failed"):
        frame_reply.endpoint._reply(frame_reply.active_request)

    frame_reply.mapped_reply.__exit__.assert_called_once()
    frame_reply.response_loan.delete.assert_called_once_with()
    frame_reply.response_loan.assume_init.assert_not_called()


def test_mapping_released_before_send(frame_reply: FrameReply) -> None:
    def copy_pixels(destination: memoryview) -> None:
        frame_reply.mapped_reply.__exit__.assert_not_called()
        destination[:] = b"rgb"

    def send() -> None:
        frame_reply.mapped_reply.__exit__.assert_called_once()
        frame_reply.prepared_reply.write_into.assert_called_once()

    frame_reply.prepared_reply.write_into.side_effect = copy_pixels
    send_response = frame_reply.response_loan.assume_init.return_value.send
    send_response.side_effect = send

    frame_reply.endpoint._reply(frame_reply.active_request)

    frame_reply.active_request.loan_slice_uninit.assert_called_once_with(
        frame_reply.prepared_reply.size
    )
    send_response.assert_called_once_with()
    frame_reply.response_loan.delete.assert_not_called()


def test_disconnect_before_allocation_skips_loan_and_copy(
    frame_reply: FrameReply,
) -> None:
    def disconnect() -> Mock:
        frame_reply.active_request.is_connected = False
        return frame_reply.prepared_reply

    frame_reply.mapped_reply.__enter__.side_effect = disconnect

    frame_reply.endpoint._reply(frame_reply.active_request)

    frame_reply.mapped_reply.__exit__.assert_called_once()
    frame_reply.active_request.loan_slice_uninit.assert_not_called()
    frame_reply.prepared_reply.write_into.assert_not_called()


def test_disconnected_client_discards_loan(frame_reply: FrameReply) -> None:
    def disconnect(destination: memoryview) -> None:
        destination[:] = b"rgb"
        frame_reply.active_request.is_connected = False

    frame_reply.prepared_reply.write_into.side_effect = disconnect

    frame_reply.endpoint._reply(frame_reply.active_request)

    frame_reply.mapped_reply.__exit__.assert_called_once()
    frame_reply.response_loan.delete.assert_called_once_with()
    frame_reply.response_loan.assume_init.assert_not_called()
