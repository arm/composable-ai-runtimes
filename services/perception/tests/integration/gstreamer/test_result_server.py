# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import ctypes
import time
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from threading import Event
from unittest.mock import Mock
from uuid import uuid4

import gi
import iceoryx2 as iox
import pytest

gi.require_version("Gst", "1.0")
from gi.repository import GLib, Gst

from perception_service.errors import ResourceExhaustedError
from perception_service.generated.inference_result.v1.PerceptionInferenceResult import (
    PerceptionInferenceResult,
)
from perception_service.generated.inference_result.v1.ReplyStatus import ReplyStatus
from perception_service.gstreamer.result_reader import (
    GstSampleRead,
    GstSampleReadStatus,
)
from perception_service.gstreamer import result_server
from perception_service.gstreamer.result_server import (
    PerceptionResultServer,
    PerceptionResultSettings,
)

from perception_service.pipeline_manager import PipelineEvent
from perception_service.pipeline_resources import pipeline_resources
from perception_service.pipeline_types import PipelineState

from .test_result_reader import PIPELINE

pytestmark = pytest.mark.integration
_RESULT_ENV = (
    "CAIRN_RESULTS_SAMPLE_WAIT_MS",
    "CAIRN_RESULTS_MAX_CLIENTS",
    "CAIRN_RESULTS_ACTIVE_REQUESTS_PER_CLIENT",
    "CAIRN_RESULTS_MAX_BORROWED_RESPONSES",
    "CAIRN_RESULTS_MAX_REPLY_MIB",
)


@pytest.fixture(autouse=True)
def isolated_result_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    for name in _RESULT_ENV:
        monkeypatch.delenv(name, raising=False)


@pytest.fixture
def perception_result_server(
    monkeypatch: pytest.MonkeyPatch,
) -> Iterator[PerceptionResultServer]:
    monkeypatch.setenv("CAIRN_RESULTS_MAX_REPLY_MIB", "1")
    server = PerceptionResultServer()
    try:
        yield server
    finally:
        server.close()


def receive(pending: iox.PendingResponse) -> iox.Response:
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        response = pending.receive()
        if response is not None:
            return response
        time.sleep(0.001)
    raise AssertionError("native response timed out")


@contextmanager
def open_client(session_id: str) -> Iterator[iox.Client]:
    node = iox.NodeBuilder.new().create(iox.ServiceType.Ipc)
    client = (
        node.service_builder(iox.ServiceName.new(session_id))
        .request_response(ctypes.c_bool, iox.Slice[ctypes.c_uint8])
        .open()
        .client_builder()
        .max_active_requests(1)
        .create()
    )
    try:
        yield client
    finally:
        client.delete()


def send_request(client: iox.Client, include_frame: bool = True) -> iox.PendingResponse:
    request = client.loan_uninit()
    request.payload().contents.value = include_frame
    return request.assume_init().send()


@contextmanager
def request_and_retain_response(
    client: iox.Client, include_frame: bool = True
) -> Iterator[iox.Response]:
    pending = send_request(client, include_frame)
    try:
        response = receive(pending)
    finally:
        pending.delete()
    try:
        yield response
    finally:
        response.delete()


def mock_reader_returning_timeout() -> Mock:
    return Mock(
        pull_sample=Mock(return_value=GstSampleRead(GstSampleReadStatus.TIMEOUT))
    )


@pytest.mark.parametrize(
    ("name", "value"),
    [
        ("CAIRN_RESULTS_MAX_CLIENTS", "0"),
        ("CAIRN_RESULTS_ACTIVE_REQUESTS_PER_CLIENT", "bogus"),
        ("CAIRN_RESULTS_MAX_REPLY_MIB", "65"),
    ],
)
def test_invalid_setting(
    name: str, value: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv(name, value)
    with pytest.raises(ValueError, match=name):
        PerceptionResultSettings.from_env()


def test_live_pipeline_returns_not_ready_before_first_frame(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("CAIRN_RESULTS_MAX_REPLY_MIB", "1")
    monkeypatch.setenv("CAIRN_RESULTS_SAMPLE_WAIT_MS", "0")
    session_id = uuid4().hex

    with pipeline_resources() as (manager, server):
        manager.start_pipeline(session_id, PIPELINE)
        server.open_session(session_id, manager.get_result_reader(session_id))

        with (
            open_client(session_id) as client,
            request_and_retain_response(client) as response,
        ):
            reply = PerceptionInferenceResult.GetRootAs(
                response.payload().as_memory_view().cast("B")
            )
            assert reply.Status() == ReplyStatus.NotReady


def test_result_worker_failure_sets_pipeline_status(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    port = Mock()
    port.receive.side_effect = iox.ReceiveError("receive failed")
    monkeypatch.setattr(result_server, "_create_server", Mock(return_value=port))
    session_id = uuid4().hex

    reported = Event()

    def on_event(event: PipelineEvent) -> None:
        if event.snapshot.status.state == PipelineState.FAILED:
            reported.set()

    with pipeline_resources() as (manager, server):
        manager.start_pipeline(session_id, PIPELINE)
        manager.subscribe(on_event)

        server.open_session(session_id, manager.get_result_reader(session_id))
        assert reported.wait(3)

        snapshot = manager.get_pipeline(session_id)
        assert snapshot is not None
        assert snapshot.status.state == PipelineState.FAILED
        assert snapshot.status.message == "result endpoint receive failed"


def test_worker_start_failure_releases_session_name(
    perception_result_server: PerceptionResultServer,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    session_id = uuid4().hex
    with monkeypatch.context() as patch:
        patch.setattr(
            result_server.Thread,
            "start",
            Mock(side_effect=RuntimeError("start failed")),
        )
        with pytest.raises(RuntimeError, match="start failed") as _failure:
            perception_result_server.open_session(
                session_id, mock_reader_returning_timeout()
            )
    # Keep the traceback alive so garbage collection cannot mask a leaked port.
    perception_result_server.open_session(session_id, mock_reader_returning_timeout())


def test_client_keeps_service_name_in_use_after_session_close(
    perception_result_server: PerceptionResultServer,
) -> None:
    session_id = uuid4().hex
    perception_result_server.open_session(session_id, mock_reader_returning_timeout())

    with open_client(session_id):
        perception_result_server.close_session(session_id)
        with pytest.raises(iox.RequestResponseCreateError, match="AlreadyExists"):
            perception_result_server.open_session(
                session_id, mock_reader_returning_timeout()
            )

    perception_result_server.open_session(session_id, mock_reader_returning_timeout())


def test_retained_response_survives_channel_reuse(
    perception_result_server: PerceptionResultServer,
) -> None:
    reader = mock_reader_returning_timeout()
    session_id = uuid4().hex
    perception_result_server.open_session(session_id, reader)
    with (
        open_client(session_id) as client,
        request_and_retain_response(client) as retained,
    ):
        reader.pull_sample.side_effect = ResourceExhaustedError("busy")
        # The fourth request reuses the first request's channel.
        for _ in range(3):
            with request_and_retain_response(client) as response:
                reply = PerceptionInferenceResult.GetRootAs(
                    response.payload().as_memory_view().cast("B")
                )
                assert reply.Status() == ReplyStatus.ResourceExhausted

        original = PerceptionInferenceResult.GetRootAs(
            retained.payload().as_memory_view().cast("B")
        )
        assert original.Status() == ReplyStatus.NotReady


def test_oversized_frame_returns_resource_exhausted(
    perception_result_server: PerceptionResultServer, empty_results: GLib.Bytes
) -> None:
    Gst.init(None)
    caps = Gst.Caps.from_string(
        "video/x-raw,format=RGBA,width=1024,height=512,framerate=30/1"
    )
    sample = Gst.Sample.new(Gst.Buffer.new(), caps, None, None)
    read = GstSampleRead(GstSampleReadStatus.SAMPLE, sample, empty_results)
    reader = Mock(pull_sample=Mock(return_value=read))
    session_id = uuid4().hex
    perception_result_server.open_session(session_id, reader)
    with (
        open_client(session_id) as client,
        request_and_retain_response(client) as response,
    ):
        reply = PerceptionInferenceResult.GetRootAs(
            response.payload().as_memory_view().cast("B")
        )
        assert reply.Status() == ReplyStatus.ResourceExhausted


def test_receive_failure_reports_session(monkeypatch: pytest.MonkeyPatch) -> None:
    reported = Event()
    failures: list[tuple[str, str]] = []

    def on_failure(session_id: str, message: str) -> None:
        failures.append((session_id, message))
        reported.set()

    port = Mock()
    port.receive.side_effect = iox.ReceiveError("receive failed")
    monkeypatch.setattr(result_server, "_create_server", Mock(return_value=port))
    server = PerceptionResultServer(on_failure=on_failure)
    session_id = uuid4().hex
    try:
        server.open_session(session_id, mock_reader_returning_timeout())
        assert reported.wait(3)
    finally:
        server.close()

    assert failures == [(session_id, "result endpoint receive failed")]


@pytest.mark.parametrize(
    "error", [iox.SendError("send failed"), RuntimeError("send failed")]
)
def test_send_failure_releases_request_and_allows_retry(
    perception_result_server: PerceptionResultServer,
    monkeypatch: pytest.MonkeyPatch,
    error: Exception,
    log_messages: list[str],
) -> None:
    session_id = uuid4().hex
    perception_result_server.open_session(session_id, mock_reader_returning_timeout())
    with open_client(session_id) as client:
        with monkeypatch.context() as patch:
            send = Mock(side_effect=error)
            patch.setattr(iox.ResponseMut, "send", send)
            pending = send_request(client)
            try:
                deadline = time.monotonic() + 3
                while pending.is_connected:
                    assert time.monotonic() < deadline, "request was not released"
                    time.sleep(0.001)
                assert pending.receive() is None
            finally:
                pending.delete()

        send.assert_called_once()
        assert any(session_id in message for message in log_messages)
        with request_and_retain_response(client) as response:
            reply = PerceptionInferenceResult.GetRootAs(
                response.payload().as_memory_view().cast("B")
            )
            assert reply.Status() == ReplyStatus.NotReady


def test_failed_shutdown_preserves_endpoint_for_retry(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("CAIRN_RESULTS_MAX_REPLY_MIB", "1")
    monkeypatch.setenv("CAIRN_RESULTS_SAMPLE_WAIT_MS", "0")
    monkeypatch.setattr(result_server, "_SHUTDOWN_GRACE_SECONDS", 0.25)
    entered, release = Event(), Event()

    def blocked_read(_timeout):
        entered.set()
        assert release.wait(3)
        return GstSampleRead(GstSampleReadStatus.TIMEOUT)

    server = PerceptionResultServer()
    session_id = uuid4().hex
    try:
        server.open_session(
            session_id, Mock(pull_sample=Mock(side_effect=blocked_read))
        )
        other_id = uuid4().hex
        server.open_session(other_id, mock_reader_returning_timeout())
        with open_client(session_id) as client:
            pending = send_request(client)
            try:
                assert entered.wait(3)
                with pytest.RaisesGroup(
                    pytest.RaisesExc(RuntimeError, match="worker did not stop")
                ):
                    server.close()
                server.open_session(other_id, mock_reader_returning_timeout())
                with pytest.raises(ValueError, match="already exists"):
                    server.open_session(session_id, mock_reader_returning_timeout())
            finally:
                release.set()
                pending.delete()
    finally:
        monkeypatch.setattr(result_server, "_SHUTDOWN_GRACE_SECONDS", 3)
        server.close()

    fresh = PerceptionResultServer()
    try:
        fresh.open_session(session_id, mock_reader_returning_timeout())
    finally:
        fresh.close()


def test_concurrent_close_waits_for_shutdown(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("CAIRN_RESULTS_MAX_REPLY_MIB", "1")
    server = PerceptionResultServer()
    endpoint = server.open_session(uuid4().hex, mock_reader_returning_timeout())
    original_close = endpoint.close
    entered, release, started = Event(), Event(), Event()

    def second_close() -> None:
        started.set()
        server.close()

    def blocked_close() -> None:
        entered.set()
        assert release.wait(3)
        original_close()

    close = Mock(side_effect=blocked_close)
    monkeypatch.setattr(endpoint, "close", close)
    try:
        with ThreadPoolExecutor(max_workers=2) as pool:
            first = pool.submit(server.close)
            try:
                assert entered.wait(3)
                second = pool.submit(second_close)
                assert started.wait(3)
                assert not second.done()
            finally:
                release.set()
            first.result(timeout=3)
            second.result(timeout=3)
            close.assert_called_once()
    finally:
        server.close()


@pytest.mark.parametrize("include_frame", [True, False])
def test_frame_request_survives_endpoint_stop(
    perception_result_server: PerceptionResultServer,
    include_frame: bool,
    empty_results: GLib.Bytes,
) -> None:
    Gst.init(None)
    caps = Gst.Caps.from_string(
        "video/x-raw,format=RGB,width=2,height=1,framerate=30/1"
    )
    buffer = Gst.Buffer.new_allocate(None, 8, None)
    assert buffer is not None
    buffer.fill(0, b"abcdef__")
    buffer.pts = 0
    sample = Gst.Sample.new(buffer, caps, None, None)
    read = GstSampleRead(GstSampleReadStatus.SAMPLE, sample, empty_results)
    reader = Mock(pull_sample=Mock(return_value=read))
    session_id = uuid4().hex
    perception_result_server.open_session(session_id, reader)
    with (
        open_client(session_id) as client,
        request_and_retain_response(client, include_frame) as response,
    ):
        perception_result_server.close_session(session_id)
        reply = PerceptionInferenceResult.GetRootAs(
            response.payload().as_memory_view().cast("B")
        )
        assert reply.Status() == ReplyStatus.Ok
        sample_info = reply.Sample()
        assert sample_info is not None and sample_info.PtsNs() == 0
        assert bytes(reply.OpkResultPacketAsNumpy()) == empty_results.get_data()
        frame = reply.Frame()
        if include_frame:
            assert frame is not None
            assert bytes(frame.Data(i) for i in range(frame.DataLength())) == b"abcdef"
        else:
            assert frame is None
