# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from dataclasses import dataclass
from enum import Enum, StrEnum, auto
from threading import Lock

import gi

gi.require_version("Gst", "1.0")
gi.require_version("GstApp", "1.0")
from gi.repository import GLib, Gst, GstApp

from perception_service.errors import (
    FailedPreconditionError,
    InternalError,
    ResourceExhaustedError,
)
from perception_service.gstreamer.errors import PipelineError
from perception_service.gstreamer.glib_dispatcher import GLibTaskDispatcher


class OpkResultField(StrEnum):
    STATUS = "status"
    MESSAGE = "message"
    PACKET = "packet"


class GstSampleReadStatus(Enum):
    SAMPLE = auto()
    TIMEOUT = auto()
    END_OF_STREAM = auto()


@dataclass(frozen=True)
class GstSampleRead:
    status: GstSampleReadStatus
    sample: Gst.Sample | None = None
    opk_result_packet: GLib.Bytes | None = None


class ResultReader:
    """One consuming reader for a session's appsink, invalidated on teardown."""

    def __init__(
        self,
        sink: GstApp.AppSink,
        opk_comm: Gst.Element,
        dispatcher: GLibTaskDispatcher,
    ) -> None:
        self._sink = sink
        self._opk_comm = opk_comm
        self._dispatcher = dispatcher
        self._lock = Lock()
        self._reading = False
        self._stopped = False
        self._failure: str | None = None

    def pull_sample(self, timeout_ns: int) -> GstSampleRead:
        if type(timeout_ns) is not int or not 0 <= timeout_ns < Gst.CLOCK_TIME_NONE:
            raise ValueError(
                "sample timeout must be finite nonnegative integer nanoseconds"
            )
        self._dispatcher._ensure_external_caller()
        with self._lock:
            self._check_available()
            if self._reading:
                raise ResourceExhaustedError("a sample read is already in progress")
            self._reading = True
        try:
            sample = self._sink.try_pull_sample(timeout_ns)
            packet = self._serialize_results(sample) if sample is not None else None
            with self._lock:
                self._check_available()
                if sample is not None:
                    return GstSampleRead(GstSampleReadStatus.SAMPLE, sample, packet)
                if self._sink.is_eos():
                    return GstSampleRead(GstSampleReadStatus.END_OF_STREAM)
                return GstSampleRead(GstSampleReadStatus.TIMEOUT)
        finally:
            with self._lock:
                self._reading = False

    def _serialize_results(self, sample: Gst.Sample) -> GLib.Bytes | None:
        buffer = sample.get_buffer()
        if buffer is None:
            raise InternalError("Result sample has no buffer")
        response = self._opk_comm.emit("serialize-results", buffer)
        if not isinstance(response, Gst.Structure) or not response.has_name(
            "opk-serialized-results"
        ):
            raise InternalError("Invalid opkcomm serialize-results response")
        status = response.get_string(OpkResultField.STATUS)
        if status == "no-metadata":
            return None
        if status != "ok":
            raise InternalError(
                response.get_string(OpkResultField.MESSAGE) or "OPK serialization failed"
            )
        packet = response.get_value(OpkResultField.PACKET)
        if not isinstance(packet, GLib.Bytes):
            raise InternalError("OPK serialization returned an invalid packet")
        # The response structure owns the boxed value returned by get_value().
        return packet.ref()

    def _check_available(self) -> None:
        if self._stopped:
            raise FailedPreconditionError("result reader's pipeline has stopped")
        if self._failure is not None:
            raise PipelineError(self._failure)

    def fail(self, message: str) -> None:
        with self._lock:
            self._failure = message

    def stop(self) -> None:
        with self._lock:
            self._stopped = True
