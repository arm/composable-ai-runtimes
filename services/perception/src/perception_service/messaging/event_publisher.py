# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

from __future__ import annotations

import queue
import threading
from collections import Counter
from collections.abc import Callable
from enum import StrEnum
from types import TracebackType
from typing import Self

from loguru import logger
from redis.exceptions import RedisError

from perception_service._proto.messaging.v1.messaging_pb2 import CairnEvent


class PublicationStat(StrEnum):
    QUEUE_DROPS = "queue_drops"
    PUBLISH_FAILURES = "publish_failures"
    RECONNECTS = "reconnects"


class PublicationStats:
    def __init__(self) -> None:
        self._counts: Counter[PublicationStat] = Counter()
        self._lock = threading.Lock()

    def increment(self, name: PublicationStat) -> int:
        with self._lock:
            self._counts[name] += 1
            return self._counts[name]

    def snapshot(self) -> dict[str, int]:
        with self._lock:
            return {name.value: self._counts[name] for name in PublicationStat}


class RedisEventPublisher:
    def __init__(
        self,
        publish: Callable[[str, bytes], object],
        stats: PublicationStats,
        max_queue_size: int = 64,
    ) -> None:
        if max_queue_size < 1:
            raise ValueError("max_queue_size must be positive")
        self._publish = publish
        self._stats = stats
        self._queue: queue.Queue[CairnEvent] = queue.Queue(max_queue_size)
        self._stop = threading.Event()
        self._thread: threading.Thread | None = None

    def submit(self, event: CairnEvent) -> None:
        while True:
            try:
                self._queue.put_nowait(event)
                return
            except queue.Full:
                try:
                    dropped = self._queue.get_nowait()
                except queue.Empty:
                    continue
                self._queue.task_done()
                total = self._stats.increment(PublicationStat.QUEUE_DROPS)
                logger.warning(
                    "Redis lifecycle queue full; dropped {} (queue_drops={})",
                    dropped.event_type,
                    total,
                )

    def start(self) -> None:
        if self._thread is not None:
            raise RuntimeError("Redis lifecycle publisher is already running")
        self._stop.clear()
        self._thread = threading.Thread(
            target=self._run,
            name="redis-lifecycle-publisher",
            daemon=True,
        )
        self._thread.start()

    def stop(self) -> None:
        self._stop.set()
        if self._thread is not None:
            self._thread.join()
            self._thread = None
        while True:
            try:
                self._queue.get_nowait()
            except queue.Empty:
                break
            self._queue.task_done()

    def _run(self) -> None:
        disconnected = False
        while not self._stop.is_set():
            try:
                event = self._queue.get(timeout=0.1)
            except queue.Empty:
                continue
            try:
                self._publish(event.topic, event.SerializeToString())
            except RedisError as error:
                failures = self._stats.increment(PublicationStat.PUBLISH_FAILURES)
                if not disconnected:
                    logger.warning(
                        "Redis lifecycle publish failed (publish_failures={}): {}",
                        failures,
                        error,
                    )
                    disconnected = True
            except Exception:
                failures = self._stats.increment(PublicationStat.PUBLISH_FAILURES)
                logger.exception(
                    "Unexpected Redis lifecycle publish failure (publish_failures={})",
                    failures,
                )
            else:
                if disconnected:
                    reconnects = self._stats.increment(PublicationStat.RECONNECTS)
                    logger.info(
                        "Redis lifecycle publication recovered (reconnects={})",
                        reconnects,
                    )
                    disconnected = False
            finally:
                self._queue.task_done()

    def __enter__(self) -> Self:
        self.start()
        return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        self.stop()
