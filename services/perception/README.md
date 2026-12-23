<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Perception Service

## Table of contents

- [Overview](#overview)
- [Installation and prerequisites](#installation-and-prerequisites)
- [Usage](#usage)
  - [First result: run inference](#first-result-run-inference)
- [API](#api)
- [Client libraries](#client-libraries)
- [Configuration](#configuration)
- [Health and verification](#health-and-verification)

## Overview

The Perception Service deploys and runs inference workflows on Cairn media
streams. It manages sessions and publishes results and lifecycle events through
Messaging Service.

## Installation and prerequisites

Requires Docker on a Linux ARM64 host.

For a prebuilt image, pull from [Docker Hub](https://hub.docker.com/r/armlimited/arm-cairn-perception-service).

```bash
docker pull armlimited/arm-cairn-perception-service:latest
```

The Docker build downloads the [OPK release](https://github.com/arm/open-perception-kit/releases)
and verifies its SHA-256 checksum.

## Usage

Start the service from the repository root:

```bash
docker compose -f services/compose.yaml up --build -d perception-service
```

Compose starts Messaging Service and Media Service before Perception Service and shares Media Service's PipeWire
socket. Clients on the Compose network use `perception-service:50053`. The
base configuration does not publish that gRPC port to the host or mount models.

Compose uses `PERCEPTION_SERVICE_UID` and `PERCEPTION_SERVICE_GID` (both
default to `10002`) for the image build and the `perception-results-ipc`
volume. Set them in the Compose environment to match a prebuilt image.
Native clients must run with the same UID as the Perception Service. If the IDs
change, stop the service and its clients before recreating the IPC volume.

### First result: run inference

Save this Compose override as `cairn-perception.override.yaml` to mount your
models and allow SDK access from the host.

```yaml
services:
  perception-service:
    ports:
      - "127.0.0.1:50053:50053"
    volumes:
      - "${CAIRN_MODELS_DIR:?Set an absolute model directory}:/models:ro"
```

From the repository root, set `CAIRN_MODELS_DIR` to the absolute path of the
directory containing your model packages. If you saved the override elsewhere,
use its path after the second `-f`.

```bash
export CAIRN_MODELS_DIR=/absolute/path/to/models
docker compose -f services/compose.yaml -f cairn-perception.override.yaml up --build -d perception-service
```

SDK clients on the host connect to `127.0.0.1:50053`.

To run inference on a camera stream, see the
[object detection example](https://github.com/Arm-Examples/composable-ai-perception-object-detection).

## API

Contract: [`cairn.perception.v1.PerceptionService`](proto/cairn/perception/v1/perception.proto).
All RPCs below are unary. The Messaging Service delivers inference results.

| RPC | Request | Response / behavior |
| --- | --- | --- |
| `ValidateWorkflow` | A `WorkflowSpec`. | Validity, validation issues, and resolved stages. |
| `DeployWorkflow` | A `WorkflowSpec`. | Accepted session or rejection with validation issues. |
| `GetSession` | `session_id`. | Session metadata, stages, debug ports, and topics. |
| `ListSessions` | Empty request. | Sessions known to the service. |
| `GetSessionSnapshot` | `session_id`. | Current session status and disabled stage IDs. |
| `StopSession` | `session_id`. | Session metadata after requesting a stop. |
| `EnableStage` | `session_id` and `stage_id`. | Session metadata after enabling a controllable stage. |
| `DisableStage` | `session_id` and `stage_id`. | Session metadata after disabling a controllable stage. |

A workflow uses a Media Service camera stream configuration and installed model IDs.
`output_events` defaults to true when omitted; leaving `output` unset disables
debug output. Use `GetSessionSnapshot` to inspect runtime state rather than
inferring successful inference from deployment acceptance.

## Client libraries

Use `cairn.perception` from the `arm-cairn` Python package.
See [SDK setup](../../lib/README.md#python-bindings) and the
[Python API reference](../../docs/python-api/index.rst).

## Configuration

Defaults below describe the packaged container. Pass overrides through Compose
`environment` or `command`; when replacing `command`, preserve the model and
schema arguments you still need.

| Setting | Default | Purpose |
| --- | --- | --- |
| `--host` / `CAIRN_BIND_HOST` | `0.0.0.0` | gRPC listener host. |
| `--port` | `50053` | gRPC listener port. |
| `--model-path` | `/models` | Model package or parent directory; may be repeated. |
| `--model-schema-path` / `OPK_MODEL_SCHEMA_PATH` | `/opt/opk/share/opk/schemas/json/v2` | Optional OPK JSON schema directory used to validate model packages. |
| `--opk-comm-host` | `127.0.0.1` | Internal `opkcomm` WebSocket host. |
| `--opk-comm-first-port` | `7001` | First port in the internal `opkcomm` WebSocket range. |
| `--redis-url` / `CAIRN_REDIS_URL` | `redis://messaging-service:6379/0` | Redis endpoint for event publication. |
| `--redis-queue-size` | `64` | Maximum pending messages per event queue. |
| `--redis-timeout` | `1.0` | Redis connect and socket timeout in seconds. |
| `LOG_LEVEL` | `INFO` | stderr log level. |
| `CAIRN_RESULTS_SAMPLE_WAIT_MS` | `2000` | Adapter sample wait (0–60000 ms), separate from the SDK deadline. |
| `CAIRN_RESULTS_MAX_CLIENTS` | `1` | Clients per endpoint (1–16). |
| `CAIRN_RESULTS_ACTIVE_REQUESTS_PER_CLIENT` | `1` | Pending requests per client (1–16). Sample reads remain serial. |
| `CAIRN_RESULTS_MAX_BORROWED_RESPONSES` | `2` | Borrowed responses per native request channel (1–16). The default lets a client retain one frame while requesting the next. At 1, holding a frame can cause `ExceedsMaxBorrows` when the channel is reused. |
| `CAIRN_RESULTS_MAX_REPLY_MIB` | `32` | Reply ceiling (1–64 MiB). A 3840 × 2160 BGRA frame needs 31.64 MiB before serialization. Increase this limit for larger replies. |

`CAIRN_RESULTS_*` limits apply per endpoint. The service controls how many
sessions can run. Higher client, request, or response limits increase shared
memory requirements for every session.

If a result worker can no longer receive requests, the service marks the
session failed and schedules cleanup. Check the session snapshot for the
failure reason and deploy a new session to resume delivery.

`--host` and `--redis-url` override their corresponding environment variables.
The default Redis hostname resolves to Messaging Service on the Compose network.

## Health and verification

The standard `grpc.health.v1.Health` service exposes:

| RPC | Request | Response / behavior |
| --- | --- | --- |
| `Check` | `service: ""` for aggregate health. | Returns the current serving status. |
| `Watch` | The same service name. | Server stream of serving-status updates. |

From the repository root, check service health:

```bash
docker compose -f services/compose.yaml exec perception-service grpc_health_probe -addr=127.0.0.1:50053
```

`SERVING` confirms API and GStreamer readiness.
