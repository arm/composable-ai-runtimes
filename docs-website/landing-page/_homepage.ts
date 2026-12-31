// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

export const homepage = {
  title: 'Composable AI Runtimes (Cairn)',
  description: 'Connect a camera, run object detection, and receive results in Python or Rust on an Arm Linux device.',
  lead: 'Build edge and physical AI applications on Arm Linux. Cairn connects live camera streams to AI models and delivers results to your Python or Rust application.',
  illustration: 'Example camera frame with a person detected on a mountain trail',
  example: {
    label: 'View example',
    href: 'https://github.com/Arm-Examples/composable-ai-perception-object-detection',
  },
};

type ServiceCard = {
  name: string;
  description: string;
  to: string;
};

export const services: ServiceCard[] = [
  {
    name: 'Media',
    description: 'Discover cameras, microphones, and speakers.',
    to: '/services/media',
  },
  {
    name: 'Perception',
    description: 'Run computer vision models on a live camera stream and control inference sessions.',
    to: '/services/perception',
  },
  {
    name: 'Messaging',
    description: 'Subscribe to device events, inference results, and session updates from your application.',
    to: '/services/messaging',
  },
];
