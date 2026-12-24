<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Composable AI Runtimes (Cairn)

## What is Cairn?

Cairn helps you build edge and physical AI applications on Arm Linux devices.
It connects live camera streams to AI models and delivers the results to your
[Python or Rust application](../lib/README.md).

## Services

Cairn consists of three services, each responsible for a specific part of
your application’s workflow.

- **[Media Service](services/media.md)** discovers cameras, microphones, and
  speakers.
- **[Perception Service](services/perception.md)** runs inference on live
  camera streams.
- **[Messaging Service](services/messaging.md)** delivers inference results
  and device events.

## Getting started

See how the three services work together in the
[object detection example](https://github.com/Arm-Examples/composable-ai-perception-object-detection).
