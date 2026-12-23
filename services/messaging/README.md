<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Messaging Service

## Table of contents

- [Overview](#overview)
- [Installation and prerequisites](#installation-and-prerequisites)
- [Usage](#usage)
  - [First result: receive a camera event](#first-result-receive-a-camera-event)
- [API](#api)
- [Client libraries](#client-libraries)
- [Configuration](#configuration)
- [Health and verification](#health-and-verification)

## Overview

The Messaging Service provides Redis publish/subscribe messaging for Cairn
services and applications.

## Installation and prerequisites

Requires Docker on a Linux ARM64 host.

For a prebuilt image, pull from [Docker Hub](https://hub.docker.com/r/armlimited/arm-cairn-messaging-service).

```bash
docker pull armlimited/arm-cairn-messaging-service:latest
```

## Usage

The Messaging Service is a broker. To receive notifications, you also need a
service that publishes them. For example, the Media Service publishes device
events.

Start the service from the repository root:

```bash
docker compose -f services/compose.yaml up --build -d messaging-service
```

Compose publishes Redis port `6379` and health port `50054` only on host loopback.
Containers on the same Compose network use `messaging-service:6379` and
`messaging-service:50054`.

### First result: receive a camera event

Start Media Service, which also starts Messaging Service, from the repository root:

```bash
docker compose -f services/compose.yaml up --build -d media-service
```

Use the Python `Notifications` API to receive and decode camera events.

```python
import asyncio
import json
from cairn.notifications import Notifications


async def main():
    received = asyncio.Event()

    async def on_notification(notification):
        event = json.loads(notification.payload)
        if event["device_type"] == "camera" and not received.is_set():
            print(event["event_type"], event["name"], event["id"])
            received.set()

    async with await Notifications.connect() as notifications:
        await notifications.subscribe("device.events", on_notification)
        print("Ready: connect or disconnect a USB camera", flush=True)
        await received.wait()


asyncio.run(main())
```

Save the example as `camera_events.py` and run it.

```bash
python camera_events.py
```

When `Ready` appears, connect or disconnect a USB camera. The script prints
the event type, camera name, and ID, then exits.

Use `json.loads(notification.payload)` to decode device events.

## API

Messaging Service uses Redis for pub/sub and gRPC for [health checks](#health-and-verification).

For details on subscribing to notifications, see the
[Python API reference](https://reference.devplatform.arm.com/composable-ai-runtimes/) and
[Rust API reference](https://docs.rs/arm-cairn/latest/cairn/).

| Operation | API | Behavior |
| --- | --- | --- |
| Receive | Python `Notifications.subscribe(topic, handler)` | Calls the handler for each received notification. |
| Unsubscribe | Python `Notifications.unsubscribe(subscription)` | Stops that subscription. |

The Python `Notifications` API does not provide a publish method.

Cairn events use the [protobuf envelope](proto/cairn/messaging/v1/messaging.proto).

## Client libraries

Use `cairn.notifications` from the `arm-cairn` Python package.
See [SDK setup](../../lib/README.md#python-bindings).

## Configuration

| Setting | Default | Purpose |
| --- | --- | --- |
| `--listen-addr` / `CAIRN_MESSAGING_API_LISTEN_ADDR` | `0.0.0.0:50054` | Health API listener address. |
| `redis.conf` | Port `6379`; bind `0.0.0.0`. | Redis server configuration. |

The listener flag takes precedence over the environment variable. The health
monitor checks `redis://127.0.0.1:6379/0`; this endpoint is fixed in the API binary.
Container environment overrides must be passed through Compose.

## Health and verification

The standard `grpc.health.v1.Health` service exposes:

| RPC | Request | Response / behavior |
| --- | --- | --- |
| `Check` | `service: ""` for aggregate health. | Returns the current serving status. |
| `Watch` | The same service name. | Server stream of serving-status updates. |

From the repository root, check service health:

```bash
docker compose -f services/compose.yaml exec messaging-service grpc_health_probe -addr=127.0.0.1:50054
```

`SERVING` confirms Redis readiness.
