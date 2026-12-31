---
title: Perception Service
description: The Perception Service uses Open Perception Kit (OPK) to run computer vision models on live camera streams.
sidebar_position: 2
---
<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Perception Service

The Perception Service uses
[Open Perception Kit (OPK)](https://github.com/arm/open-perception-kit) to run
computer vision models on live camera streams. You get inference results
without having to build or maintain a video processing pipeline.

## Capabilities

- **Workflow execution:** validate and deploy workflows using camera
  configurations from [Media](media.md) and models installed in the service.
- **Session control:** inspect and stop sessions, and enable or disable
  inference stages.
- **Results and events:** request inference results and optional frames through
  shared memory with `session.get_result()`. Receive session and stage events
  through [Messaging](messaging.md).

## Get started

See the [Perception Service README](https://github.com/arm/composable-ai-runtimes/blob/main/services/perception/README.md)
for more information.
