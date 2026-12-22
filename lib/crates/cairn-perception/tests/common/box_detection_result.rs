// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use open_perception_kit::Envelope;
use open_perception_kit::fb::open_perception_kit::metadata as opk;

pub fn box_detection_result(confidence: f32) -> Vec<u8> {
    let mut detection = opk::BoxDetectionT::default();
    detection.confidence = confidence;
    let mut detections = opk::BoxDetectionsT::default();
    detections.detections = Some(vec![detection]);
    let mut envelope = Envelope::new();
    envelope.add(detections);
    envelope.serialize()
}
