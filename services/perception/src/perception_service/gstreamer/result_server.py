# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import ctypes
import os
from collections.abc import Callable
from dataclasses import dataclass
from threading import Event, Lock, Thread
from typing import Self

import flatbuffers
import gi
import iceoryx2 as iox
from loguru import logger

gi.require_version("Gst", "1.0")
from gi.repository import Gst

from perception_service.errors import ResourceExhaustedError
from perception_service.generated.inference_result.v1.ReplyStatus import ReplyStatus
from perception_service.gstreamer.reply_builder import (
    pull_gst_sample_and_build_perception_result_reply,
    serialize_error_reply,
)
from perception_service.gstreamer.result_reader import ResultReader

_MIB = 1024 * 1024
_REPLY_OVERHEAD_BYTES = 4096
_POLL_SECONDS = 0.01
_SHUTDOWN_GRACE_SECONDS = 1


def _env_int(name: str, default: int, minimum: int, maximum: int) -> int:
    message = f"{name} must be an integer from {minimum} to {maximum}"
    try:
        value = int(os.environ.get(name, default))
    except ValueError as exc:
        raise ValueError(message) from exc
    if not minimum <= value <= maximum:
        raise ValueError(message)
    return value


@dataclass(frozen=True)
class PerceptionResultSettings:
    max_clients: int
    active_requests_per_client: int
    max_borrowed_responses: int
    max_reply_bytes: int
    sample_wait_ns: int

    @classmethod
    def from_env(cls) -> Self:
        clients = _env_int(
            "CAIRN_RESULTS_MAX_CLIENTS", default=1, minimum=1, maximum=16
        )
        active = _env_int(
            "CAIRN_RESULTS_ACTIVE_REQUESTS_PER_CLIENT", default=1, minimum=1, maximum=16
        )
        borrowed = _env_int(
            "CAIRN_RESULTS_MAX_BORROWED_RESPONSES", default=2, minimum=1, maximum=16
        )
        reply_mib = _env_int(
            "CAIRN_RESULTS_MAX_REPLY_MIB", default=32, minimum=1, maximum=64
        )
        wait_ms = _env_int(
            "CAIRN_RESULTS_SAMPLE_WAIT_MS", default=2000, minimum=0, maximum=60_000
        )

        return cls(
            max_clients=clients,
            active_requests_per_client=active,
            max_borrowed_responses=borrowed,
            max_reply_bytes=reply_mib * _MIB,
            sample_wait_ns=wait_ms * Gst.MSECOND,
        )


class PerceptionResultServer:
    def __init__(self, on_failure: Callable[[str, str], None] | None = None) -> None:
        self._on_failure = on_failure
        self._settings = PerceptionResultSettings.from_env()
        self._node = iox.NodeBuilder.new().create(iox.ServiceType.Ipc)
        self._sessions: dict[str, PerceptionResultEndpoint] = {}
        # Only lifecycle operations take this lock, never the workers we join.
        self._lock = Lock()
        self._closed = False

    def open_session(
        self, session_id: str, reader: ResultReader
    ) -> "PerceptionResultEndpoint":
        with self._lock:
            if self._closed:
                raise RuntimeError("result server is closed")
            if session_id in self._sessions:
                raise ValueError(
                    f"result endpoint for session {session_id} already exists"
                )
            endpoint = PerceptionResultEndpoint(
                self._node, session_id, reader, self._settings, self._on_failure
            )
            self._sessions[session_id] = endpoint
            return endpoint

    def close_session(self, session_id: str) -> None:
        with self._lock:
            if self._closed:
                raise RuntimeError("result server is closed")
            endpoint = self._sessions.get(session_id)
            if endpoint is None:
                return
            endpoint.close()
            del self._sessions[session_id]

    def close(self) -> None:
        with self._lock:
            if self._closed:
                return
            for endpoint in self._sessions.values():
                endpoint.request_stop()

            failures: list[Exception] = []
            for session_id, endpoint in list(self._sessions.items()):
                try:
                    endpoint.close()
                except Exception as exc:
                    failures.append(exc)
                else:
                    del self._sessions[session_id]
            if failures:
                raise ExceptionGroup("result endpoints failed to close", failures)
            del self._node
            self._closed = True


class PerceptionResultEndpoint:
    def __init__(
        self,
        node: iox.Node,
        session_id: str,
        reader: ResultReader,
        settings: PerceptionResultSettings,
        on_failure: Callable[[str, str], None] | None = None,
    ) -> None:
        self._on_failure = on_failure
        self._reader = reader
        self._builder = flatbuffers.Builder(0)
        self._settings = settings
        self._stop = Event()
        self._session_id = session_id
        self._worker_thread = Thread(
            target=self._run, name=f"result-{session_id}", daemon=True
        )
        self._server = _create_server(node, session_id, settings)
        try:
            self._worker_thread.start()
        except BaseException:
            self._server.delete()
            raise

    def _run(self) -> None:
        while not self._stop.is_set():
            try:
                active = self._server.receive()
            except Exception:
                logger.exception("result endpoint {} receive failed", self._session_id)
                if self._on_failure is not None and not self._stop.is_set():
                    self._on_failure(self._session_id, "result endpoint receive failed")
                return

            if active is None:
                self._stop.wait(_POLL_SECONDS)
                continue

            self._handle_request(active)

    def _handle_request(self, active: iox.ActiveRequest) -> None:
        try:
            if self._can_reply(active):
                self._reply(active)
        except (
            iox.LoanError,
            iox.SendError,
            MemoryError,
            ResourceExhaustedError,
        ) as exc:
            logger.error(
                "result endpoint {} response failed ({}): {}",
                self._session_id,
                type(exc).__name__,
                exc,
            )
        except Exception:
            logger.exception(
                "result endpoint {} unexpected response failure", self._session_id
            )
        finally:
            active.delete()

    def _can_reply(self, active: iox.ActiveRequest) -> bool:
        return not self._stop.is_set() and active.is_connected

    def _reply(self, active: iox.ActiveRequest) -> None:
        include_frame = active.payload().contents.value
        try:
            reply = self._build_reply(include_frame)
        except MemoryError:
            raise
        except (ResourceExhaustedError, flatbuffers.builder.BuilderSizeError) as exc:
            logger.error(
                "result endpoint {} reply too large: {}", self._session_id, exc
            )
            reply = serialize_error_reply(ReplyStatus.ResourceExhausted)
        except Exception:
            logger.exception(
                "result endpoint {} failed to build reply", self._session_id
            )
            reply = serialize_error_reply(ReplyStatus.InternalError)

        self._send_reply(active, reply)

    def _build_reply(self, include_frame: bool) -> memoryview:
        builder = self._builder
        builder.Clear()
        reply_offset = pull_gst_sample_and_build_perception_result_reply(
            builder,
            self._reader,
            self._settings.sample_wait_ns,
            include_frame=include_frame,
            max_packed_frame_bytes=self._settings.max_reply_bytes
            - _REPLY_OVERHEAD_BYTES,
        )
        builder.Finish(reply_offset)
        reply = memoryview(builder.Bytes)[builder.Head() :]
        if len(reply) > self._settings.max_reply_bytes:
            raise ResourceExhaustedError("serialized result exceeds response capacity")
        return reply

    def _send_reply(self, active: iox.ActiveRequest, reply: memoryview) -> None:
        loan = active.loan_slice_uninit(len(reply))
        try:
            with loan.payload().as_memory_view().cast("B") as destination:
                destination[:] = reply
            # Recheck after copying the response into shared memory.
            if self._can_reply(active):
                loan.assume_init().send()
            else:
                loan.delete()
        except BaseException:
            loan.delete()
            raise

    def request_stop(self) -> None:
        self._stop.set()

    def close(self) -> None:
        self.request_stop()
        # Allow for one bounded sample wait, then response assembly and scheduling.
        timeout_seconds = (
            self._settings.sample_wait_ns / Gst.SECOND + _SHUTDOWN_GRACE_SECONDS
        )
        self._worker_thread.join(timeout_seconds)
        if self._worker_thread.is_alive():
            raise RuntimeError("result endpoint worker did not stop")
        # iceoryx2 takes the native handle once, so repeated closes are safe.
        self._server.delete()


def _create_server(
    node: iox.Node, session_id: str, settings: PerceptionResultSettings
) -> iox.Server:
    service = (
        node.service_builder(iox.ServiceName.new(session_id))
        .request_response(ctypes.c_bool, iox.Slice[ctypes.c_uint8])
        .max_servers(1)
        .max_clients(settings.max_clients)
        .max_nodes(settings.max_clients + 1)
        .max_active_requests_per_client(settings.active_requests_per_client)
        .max_loaned_requests(1)
        .max_response_buffer_size(1)
        .max_borrowed_responses_per_pending_response(settings.max_borrowed_responses)
        .enable_safe_overflow_for_requests(False)
        .enable_safe_overflow_for_responses(False)
        .enable_fire_and_forget_requests(False)
        .create()
    )

    return (
        service.server_builder()
        .initial_max_slice_len(settings.max_reply_bytes)
        .allocation_strategy(iox.AllocationStrategy.Static)
        .max_loaned_responses_per_request(1)
        .backpressure_strategy(iox.BackpressureStrategy.DiscardData)
        .create()
    )
