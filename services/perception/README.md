<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Perception Service

The Perception Service deploys and runs inference workflows on Cairn camera streams.

## Building and Dependencies

Install [uv](https://docs.astral.sh/uv/getting-started/installation/).

On Debian or Ubuntu, install the native dependencies:

```bash
sudo apt-get update
sudo apt-get install \
  build-essential \
  gir1.2-gst-plugins-base-1.0 \
  gir1.2-gstreamer-1.0 \
  gstreamer1.0-pipewire \
  gstreamer1.0-plugins-base \
  gstreamer1.0-plugins-good \
  gstreamer1.0-tools \
  libcairo2-dev \
  libgirepository-2.0-dev \
  pkg-config
```

On ARM64 Linux, also install [Rust and Cargo](https://www.rust-lang.org/tools/install)
and `libclang-dev` to build iceoryx2 from source. The Docker build supplies
these dependencies for you.

Run service-specific commands from `services/perception`.

Initialize the project environment:

```bash
uv sync --locked
```

Build the service image:

```bash
docker compose build perception-service
```

This requires an ARM64 Docker host. The build downloads the
[OPK release](https://github.com/arm/open-perception-kit/releases)
and verifies its SHA256.

## Running

Logs are written to stderr at `LOG_LEVEL` (`INFO` by default).

From the repository root, run the full service stack with:

```bash
docker compose -f services/compose.yaml up --build
```

Compose uses `PERCEPTION_SERVICE_UID` and `PERCEPTION_SERVICE_GID` (both
default to `10002`) for the image build and the `perception-results-ipc`
volume. Set them in the Compose environment to match a prebuilt image.
Native clients must run with the same UID as Perception. If the IDs change,
stop the service and its clients before recreating the IPC volume.

### Service

```bash
uv run perception_service
```

| Argument | Default | Description |
| --- | --- | --- |
| `--host` | `0.0.0.0` | gRPC listener host. |
| `--port` | `50053` | gRPC listener port. |
| `--model-path` | Not set | Model package or parent directory; may be repeated. |
| `--model-schema-path` | Not set | Optional OPK JSON schema directory used to validate model packages. |
| `--opk-comm-host` | `127.0.0.1` | Internal `opkcomm` WebSocket host. |
| `--opk-comm-first-port` | `7001` | First port in the internal `opkcomm` WebSocket range. |
| `--redis-url` | `redis://messaging-service:6379/0` | Redis endpoint for event publication. |
| `--redis-queue-size` | `64` | Maximum pending messages per event queue. |
| `--redis-timeout` | `1.0` | Redis connect and socket timeout in seconds. |

### Environment

| Variable | Default | Meaning |
| --- | --- | --- |
| `CAIRN_BIND_HOST` | `0.0.0.0` | Default for `--host`. |
| `CAIRN_REDIS_URL` | `redis://messaging-service:6379/0` | Default for `--redis-url`. |
| `LOG_LEVEL` | `INFO` | Logging level on stderr. |
| `OPK_MODEL_SCHEMA_PATH` | `/opt/opk/share/opk/schemas/json/v2` | Packaged image's default for `--model-schema-path`. |
| `CAIRN_RESULTS_SAMPLE_WAIT_MS` | `2000` | Adapter sample wait (0–60000 ms), separate from the SDK deadline. |
| `CAIRN_RESULTS_MAX_CLIENTS` | `1` | Clients per endpoint (1–16). |
| `CAIRN_RESULTS_ACTIVE_REQUESTS_PER_CLIENT` | `1` | Pending requests per client (1–16); sample reads remain serial. |
| `CAIRN_RESULTS_MAX_BORROWED_RESPONSES` | `2` | Borrowed responses per native request channel (1–16). The default lets a client retain one frame while requesting the next. At 1, holding a frame can cause `ExceedsMaxBorrows` when the channel is reused. |
| `CAIRN_RESULTS_MAX_REPLY_MIB` | `32` | Reply ceiling (1–64 MiB). A 3840 × 2160 BGRA frame needs 31.64 MiB before serialization. Increase this limit for larger replies. |

`CAIRN_RESULTS_*` limits apply per endpoint. The service controls how many
sessions can run. Higher client, request, or response limits increase shared
memory requirements for every session.

If a result worker can no longer receive requests, the service marks the
session failed and schedules cleanup. Check the session snapshot for the
failure reason and deploy a new session to resume delivery.

Without a model path, the service starts with no registered models. A model
package contains `opchain.json`, `model.json`, and its referenced model files.
OPK packages use v2 descriptors and `opk-*` operation IDs.

The package directory name becomes the model ID used by workflow inference
stages. For example:

```bash
uv run perception_service \
  --model-path /absolute/path/to/models \
  --model-path /absolute/path/to/custom-model
```

The container defaults to `--model-path /models`. Empty model directories warn
but allow startup; missing or non-directory paths still fail.

### OPK integration

The [Open Perception Kit (OPK)](https://github.com/arm/open-perception-kit)
integration appends hidden `opkperformance` and `opkcomm` stages after inference. `opkcomm` emits opaque `FrameResults` packets
over WebSocket. The `--opk-comm-host` and `--opk-comm-first-port` arguments
configure a contiguous WebSocket range with one port per active pipeline.

Each result-producing pipeline gets its own `opkcomm` WebSocket port and
advertises a session-specific Redis topic:

```text
cairn.perception.sessions.<session-id>.results
```

Messages use the protobuf `CairnEvent` envelope. Its payload is the original
opaque `FrameResults` packet; Perception does not decode it. Publication uses a
bounded queue, drops the oldest pending result under backpressure, and resumes
with new results after Redis recovers. It does not provide durable replay.

A workflow can request the OPK debug output through `DebugOutput`. Port values
of zero use the defaults: HTTP `9999`, WebSocket signaling `8000`, and control
WebSocket `8001`. A successful deployment returns the resolved ports in
`PerceptionSession.debug_endpoint`. Docker Compose publishes the default ports
on the host's loopback interface. Custom ports require corresponding Compose
port mappings. The default metadata WebSocket range (`7001`–`7016`) is also
published on loopback for the browser result panels; custom metadata ranges need
matching mappings. Debug annotations are rendered by the browser and can be hidden.

### Readiness

Perception exposes `grpc.health.v1.Health/Check` with these service names:

| Service name | Meaning |
| --- | --- |
| `""` | Aggregate API and GStreamer readiness. |
| `cairn.perception.v1.PerceptionService` | gRPC API readiness. |
| `cairn.perception.runtime.gstreamer` | GStreamer runtime and GLib dispatcher readiness. |

Checks start as `NOT_SERVING`; `""` becomes `SERVING` when both components are ready.

## Testing

Run the tests that do not require the packaged service with:

```bash
uv run pytest -m "not e2e"
```

Run the unit or integration test category directly with:

```bash
uv run pytest -m unit
uv run pytest -m integration
```

To reproduce the containerized integration test environment on an ARM64
Docker host, build the production-derived test image and run the integration
suite in it.

```bash
docker compose \
  -f compose.yaml \
  -f tests/integration/compose.yaml \
  build perception-integration-tests
docker compose \
  -f compose.yaml \
  -f tests/integration/compose.yaml \
  run --rm --no-deps perception-integration-tests
```

To run the E2E tests with Docker:

```bash
uv run pytest -m e2e
```
