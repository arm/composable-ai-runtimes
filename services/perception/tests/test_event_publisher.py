# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

import threading

import pytest
from redis.exceptions import ConnectionError

from perception_service._proto.messaging.v1.messaging_pb2 import CairnEvent
from perception_service.messaging.event_publisher import (
    PublicationStats,
    RedisEventPublisher,
)
from perception_service.messaging.lifecycle import LifecyclePublisher

pytestmark = pytest.mark.unit


def test_bounded_queue_drops_the_oldest_event() -> None:
    published: list[str] = []
    received = threading.Event()

    def publish(channel: str, _payload: bytes) -> None:
        published.append(channel)
        if len(published) == 2:
            received.set()

    stats = PublicationStats()
    publisher = RedisEventPublisher(publish, stats, max_queue_size=2)
    publisher.submit(CairnEvent(topic="first"))
    publisher.submit(CairnEvent(topic="second"))
    publisher.submit(CairnEvent(topic="third"))

    with publisher:
        assert received.wait(1)

    assert published == ["second", "third"]
    assert stats.snapshot()["queue_drops"] == 1


def test_failed_events_are_not_retried_and_publishing_recovers() -> None:
    attempted: list[str] = []
    failed = threading.Event()
    recovered = threading.Event()

    def publish(channel: str, _payload: bytes) -> None:
        attempted.append(channel)
        if channel != "third":
            if channel == "second":
                failed.set()
            raise ConnectionError("Redis unavailable")
        recovered.set()

    stats = PublicationStats()
    with RedisEventPublisher(publish, stats, max_queue_size=2) as publisher:
        publisher.submit(CairnEvent(topic="first"))
        publisher.submit(CairnEvent(topic="second"))
        assert failed.wait(1)
        publisher.submit(CairnEvent(topic="third"))
        assert recovered.wait(1)

    assert attempted == ["first", "second", "third"]
    assert stats.snapshot()["publish_failures"] == 2
    assert stats.snapshot()["reconnects"] == 1


def test_unexpected_publish_failure_does_not_stop_the_worker() -> None:
    attempted: list[str] = []
    recovered = threading.Event()

    def publish(channel: str, _payload: bytes) -> None:
        attempted.append(channel)
        if channel == "first":
            raise RuntimeError("unexpected failure")
        recovered.set()

    stats = PublicationStats()
    with RedisEventPublisher(publish, stats) as publisher:
        publisher.submit(CairnEvent(topic="first"))
        publisher.submit(CairnEvent(topic="second"))
        assert recovered.wait(1)

    assert attempted == ["first", "second"]
    assert stats.snapshot()["publish_failures"] == 1


def test_publishes_the_canonical_cairn_event() -> None:
    published: list[tuple[str, bytes]] = []
    received = threading.Event()

    def publish(channel: str, payload: bytes) -> None:
        published.append((channel, payload))
        received.set()

    with RedisEventPublisher(publish, PublicationStats()) as publisher:
        LifecyclePublisher(publisher).start_session("session-123", [], enabled=True)
        assert received.wait(1)

    channel, payload = published[0]
    event = CairnEvent.FromString(payload)
    assert channel == "cairn.perception.sessions.session-123.events"
    assert event.origin == "cairn.perception-service"
    assert event.event_type == "cairn.perception.session.starting"
    assert event.topic == channel
    assert event.HasField("timestamp")
    assert event.payload == b'{"session_id":"session-123","state":"starting"}'


def test_start_rejects_an_already_running_publisher() -> None:
    publisher = RedisEventPublisher(lambda _channel, _payload: None, PublicationStats())
    with publisher:
        with pytest.raises(RuntimeError, match="already running"):
            publisher.start()


def test_stop_discards_pending_events_before_restart() -> None:
    attempted: list[str] = []
    publishing = threading.Event()
    release = threading.Event()
    restarted = threading.Event()

    def publish(channel: str, _payload: bytes) -> None:
        attempted.append(channel)
        if channel == "first":
            publishing.set()
            release.wait(1)
        else:
            restarted.set()

    publisher = RedisEventPublisher(publish, PublicationStats())
    publisher.start()
    publisher.submit(CairnEvent(topic="first"))
    assert publishing.wait(1)
    publisher.submit(CairnEvent(topic="second"))

    stopper = threading.Thread(target=publisher.stop)
    stopper.start()
    assert publisher._stop.wait(1)
    release.set()
    stopper.join(1)
    assert not stopper.is_alive()

    publisher.start()
    publisher.submit(CairnEvent(topic="third"))
    assert restarted.wait(1)
    publisher.stop()

    assert attempted == ["first", "third"]
