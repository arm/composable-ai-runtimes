<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Media Service

The Media Service uses PipeWire to discover connected devices and report their supported stream formats.

## Building and Dependencies

The media service consists of two binaries. One handles the API communications and the other handles notifications from PipeWire.

Dependencies:

- Rust toolchain with `cargo`
- `protoc` available on `PATH`, or set via `PROTOC`
- PipeWire 1.6.2 (or newer) libraries available via `pkg-config`

Run all commands from `services/media`.

To build the API binary locally:

```bash
cargo build --bin api
```

To build the notifications binary:

```bash
cargo build --bin notifications
```

## Running

Logs are labeled by source, such as `api` or `notifications`, and `RUST_LOG`
controls the tracing filter. API logs include request context. Notification
logs include device details, publish results, and Redis reconnect attempts.

### API

To run the API server locally:

```bash
cargo run --bin api
```

By default it listens on `0.0.0.0:50051`. Override that with `--listen-addr`:

```bash
cargo run --bin api -- --listen-addr 127.0.0.1:50052
```

Or set `CAIRN_MEDIA_API_LISTEN_ADDR`:

```bash
CAIRN_MEDIA_API_LISTEN_ADDR=127.0.0.1:50052 cargo run --bin api
```

`ListDevices` returns a list of available cameras, microphones, and speakers.

To query a device's formats, call `GetDeviceStreamConfigurations` with
`device_id` set to the `id` returned by `ListDevices`. Format discovery can
fail even when `ListDevices` succeeds.

- Cameras return `video_format` with resolution, pixel format, and frame rate.
  Set `video_format` in the request to filter camera configurations.
- Microphones and speakers return `audio_format` with sample rate, channel count,
  sample format, channel layout, and interleaving.

The default gRPC health check reports `SERVING` when the API accepts requests.
It does not check PipeWire or device availability.

### Notifications

To run the notifications binary locally with the default Redis settings:

```bash
cargo run --bin notifications
```

By default it connects to Redis at `127.0.0.1:6379` and publishes camera and
microphone events to `device.events`. These Redis environment variables are
optional overrides:

- `PWC_REDIS_HOST`
- `PWC_REDIS_PORT`
- `PWC_REDIS_CHANNEL_EVENTS`
- `PWC_REDIS_PASSWORD`

Device event publishing is best effort: failed events are logged but not retried.

### Container

Build and start the media service container:

```bash
docker compose up --build
```

## Testing

To run the binaries, library tests, and any integration tests:

```bash
cargo test --lib --bins --tests
```
