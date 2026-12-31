---
title: Messaging Service
description: The Messaging Service delivers notifications between Cairn services and your applications.
sidebar_position: 3
---
<!---
SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
SPDX-License-Identifier: Apache-2.0
--->

# Messaging Service

The Messaging Service delivers notifications between Cairn services and your
applications. It enables lightweight, event-driven workflows where services
and applications can respond to events independently.

## Capabilities

- **Service events:** receive [Media device events](media.md) and
  [Perception session and stage lifecycle events](perception.md).
- **Topic subscriptions:** subscribe asynchronous Python handlers to the topics
  your application needs.
- **Subscription management:** remove individual subscriptions or close them all
  when the application exits.

## Get started

See the [Messaging Service README](https://github.com/arm/composable-ai-runtimes/blob/main/services/messaging/README.md)
for more information.
