# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

"""Run inside the frame-client container against the packaged service."""

import time
from collections.abc import Iterator

import iceoryx2 as iox
import numpy as np
import pytest

from perception_service._proto.perception.v1 import perception_pb2_grpc
from perception_service.generated.inference_result.v1.PerceptionInferenceResult import (
    PerceptionInferenceResult,
)
from perception_service.generated.inference_result.v1.PixelFormat import PixelFormat
from perception_service.generated.inference_result.v1.ReplyStatus import ReplyStatus

from ..result_client import open_client, request_and_retain_response, send_request
from .test_deploy_workflow import (
    READINESS_TIMEOUT_SECONDS,
    deploy_workflow,
    stop_workflow,
)

pytestmark = pytest.mark.e2e


@pytest.fixture
def e2e_grpc_address() -> str:
    return "perception-service:50053"


@pytest.fixture
def iceoryx_user_client(
    e2e_perception_stub: perception_pb2_grpc.PerceptionServiceStub,
) -> Iterator[iox.Client]:
    session = deploy_workflow(e2e_perception_stub, "frame-access")
    try:
        with open_client(session.id) as result_client:
            yield result_client
    finally:
        stop_workflow(e2e_perception_stub, session)


def request_result(
    client: iox.Client, *, include_frame: bool = True
) -> PerceptionInferenceResult:
    deadline = time.monotonic() + READINESS_TIMEOUT_SECONDS
    while True:
        with request_and_retain_response(client, include_frame) as response:
            # The native loan ends before the caller inspects the FlatBuffer.
            payload = bytes(response.payload().as_memory_view().cast("B"))
        result = PerceptionInferenceResult.GetRootAs(payload)
        if result.Status() != ReplyStatus.NotReady or time.monotonic() >= deadline:
            assert result.Status() == ReplyStatus.Ok, result.ErrorMessage()
            return result


def test_session_accepts_result_requests(iceoryx_user_client: iox.Client) -> None:
    request_result(iceoryx_user_client)


def test_successful_result_has_sample_info(iceoryx_user_client: iox.Client) -> None:
    result = request_result(iceoryx_user_client, include_frame=False)
    assert result.ErrorMessage() is None
    sample = result.Sample()
    assert sample is not None
    # A missing timestamp should be None, not the number GStreamer uses for it.
    pts_ns = sample.PtsNs()
    assert pts_ns is None or 0 <= pts_ns < (1 << 64) - 1


def test_result_frame_reconstructs_source_image(
    iceoryx_user_client: iox.Client,
) -> None:
    frame = request_result(iceoryx_user_client).Frame()
    assert frame is not None
    assert frame.Format() == PixelFormat.BGRA8
    pixels = np.reshape(frame.DataAsNumpy(), (frame.Height(), frame.Width(), 4))
    # Allow rounding in the YUY2 conversion.
    np.testing.assert_allclose(
        pixels, np.broadcast_to([0, 0, 255, 255], (480, 640, 4)), atol=5
    )


def test_result_excludes_frame_when_include_frame_is_false(
    iceoryx_user_client: iox.Client,
) -> None:
    assert request_result(iceoryx_user_client, include_frame=False).Frame() is None


def test_session_accepts_repeated_result_requests(
    iceoryx_user_client: iox.Client,
) -> None:
    request_result(iceoryx_user_client)
    request_result(iceoryx_user_client)


def test_stopped_session_rejects_result_requests(
    e2e_perception_stub: perception_pb2_grpc.PerceptionServiceStub,
) -> None:
    session = deploy_workflow(e2e_perception_stub, "stop-frame-access")
    with open_client(session.id) as client:
        try:
            request_result(client)
        finally:
            stop_workflow(e2e_perception_stub, session)

        pending = send_request(client)
        try:
            deadline = time.monotonic() + 3
            while pending.is_connected and time.monotonic() < deadline:
                time.sleep(0.001)
            assert not pending.is_connected, "post-stop request stayed connected"
            assert pending.receive() is None
        finally:
            pending.delete()
