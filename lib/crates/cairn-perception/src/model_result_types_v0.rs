// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use open_perception_kit::fb::open_perception_kit::metadata as opk;

use crate::model_result::{ObjectMetadata, ProducerInfo};

/// Metadata describing the layer that produced a result.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct LayerInfo {
    pub engine: Option<String>,
    pub model: Option<String>,
    pub tags: Option<String>,
    pub infer_element_id: Option<String>,
    pub label_family: Option<String>,
    pub content_type: Option<String>,
    pub compositing_mode: Option<String>,
    pub producer: Option<ProducerInfo>,
}

impl From<opk::LayerInfoT> for LayerInfo {
    fn from(value: opk::LayerInfoT) -> Self {
        Self {
            engine: value.engine,
            model: value.model,
            tags: value.tags,
            infer_element_id: value.infer_element_id,
            label_family: value.label_family,
            content_type: value.content_type,
            compositing_mode: value.compositing_mode,
            producer: value.producer.map(|nested| (*nested).into()),
        }
    }
}

/// Axis-aligned bounding box.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl From<opk::BoundingBoxT> for BoundingBox {
    fn from(value: opk::BoundingBoxT) -> Self {
        Self {
            x: value.x,
            y: value.y,
            width: value.width,
            height: value.height,
        }
    }
}

/// One detected object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct BoxDetection {
    pub object: Option<ObjectMetadata>,
    pub bounding_box: Option<BoundingBox>,
    pub confidence: f32,
    pub class_id: i32,
    pub text: Option<String>,
}
