<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Media Service

## Table of contents

- [Overview](#overview)
- [Installation and prerequisites](#installation-and-prerequisites)
- [Usage](#usage)
  - [Notifications](#notifications)
  - [Discover devices](#discover-devices)
- [API](#api)
- [Client libraries](#client-libraries)
- [Configuration](#configuration)
- [Health and verification](#health-and-verification)

## Overview

The Media Service discovers cameras, microphones, and speakers exposed by
PipeWire and reports their video or audio stream configurations. It publishes
device lifecycle events through the Messaging Service.

## Installation and prerequisites

Requires Docker on a Linux ARM64 host.

For a prebuilt image, pull from [Docker Hub](https://hub.docker.com/u/armlimited).

```bash
docker pull armlimited/arm-cairn-media-service:latest
```

## Usage

Start the service from the repository root:

```bash
docker compose -f services/compose.yaml up --build -d media-service
```

### Notifications

Media Service publishes device events to `device.events` by default. It logs failed
publications without retrying them.

### Discover devices

Install [`arm-cairn`](https://pypi.org/project/arm-cairn/) from PyPI, then use
the Python `Media` API to discover devices.

```python
import asyncio
from cairn.media import Media


async def main():
    media = await Media.connect("http://127.0.0.1:50051")
    devices = media.list_devices()
    print(f"Found {len(devices)} device(s)")
    for device in devices:
        print(device.id, device.name, device.device_type)


asyncio.run(main())
```

Save the example as `discover_devices.py` and run it.

```bash
python discover_devices.py
```

The script prints the device count and each device's ID, name, and type.
IDs may change after a restart.

## API

Contract: [`cairn.media.v1.MediaService`](proto/media_service.proto).
All RPCs below are unary.

| RPC | Request | Response / behavior |
| --- | --- | --- |
| `ListDevices` | Optional `device_type`: `DEVICE_TYPE_CAMERA`, `DEVICE_TYPE_MICROPHONE`, or `DEVICE_TYPE_SPEAKER`; omit to list all types. | Devices with `id`, `name`, and `device_type`. |
| `GetDeviceStreamConfigurations` | Discovered `device_id`; optional `video_format` filter for cameras only. | Configurations with `device_id`, PipeWire `target`, and either `video_format` or `audio_format`. |

- Cameras return `video_format` with resolution, pixel format, and frame rate.
- Microphones and speakers return `audio_format` with sample rate, channel count,
  sample format, channel layout, and interleaving.

## Client libraries

- For Python, use `cairn.media` from
  [`arm-cairn` on PyPI](https://pypi.org/project/arm-cairn/).
- For Rust, use `cairn::media` from
  [`arm-cairn` on crates.io](https://crates.io/crates/arm-cairn).

## Configuration

| Setting | Default | Purpose |
| --- | --- | --- |
| `--listen-addr` / `CAIRN_MEDIA_API_LISTEN_ADDR` | `0.0.0.0:50051` | API listener address. |
| `PWC_REDIS_HOST` | `127.0.0.1` | Notification Redis host. |
| `PWC_REDIS_PORT` | `6379` | Notification Redis port. |
| `PWC_REDIS_CHANNEL_EVENTS` | `device.events` | Device-event channel. |
| `PWC_REDIS_PASSWORD` | Unset | Optional Redis authentication password. |
| `RUST_LOG` | `info` | Tracing filter for both binaries. |

The listener flag takes precedence over the environment variable. Redis settings
are environment variables for the notifications process. Container overrides
must be passed into the container through Compose.

Logs are labeled by source, such as `api` or `notifications`. API logs include
request context. Notification logs include device details, publish results,
and Redis reconnect attempts.

## Health and verification

The standard `grpc.health.v1.Health` service exposes:

| RPC | Request | Response / behavior |
| --- | --- | --- |
| `Check` | `service: ""` for aggregate health. | Returns the current serving status. |
| `Watch` | The same service name. | Server stream of serving-status updates. |

From the repository root, check service health:

```bash
docker compose -f services/compose.yaml exec media-service grpc_health_probe -addr=127.0.0.1:50051
```

`SERVING` confirms API readiness. The health check does not test PipeWire or
device availability.
