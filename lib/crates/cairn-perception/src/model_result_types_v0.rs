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

/// One possible classification result, with a confidence score, numeric class
/// identifier, optional human-readable label, and bounding box coordinates.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ClassificationCandidate {
    pub confidence: f32,
    pub class_id: i32,
    pub text: Option<String>,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl From<opk::ClassificationCandidateT> for ClassificationCandidate {
    fn from(value: opk::ClassificationCandidateT) -> Self {
        Self {
            confidence: value.confidence,
            class_id: value.class_id,
            text: value.text,
            x: value.x,
            y: value.y,
            width: value.w,
            height: value.h,
        }
    }
}

/// Classification candidates associated with one object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct Classification {
    pub object: Option<ObjectMetadata>,
    pub candidates: Option<Vec<ClassificationCandidate>>,
}

impl From<opk::ClassificationT> for Classification {
    fn from(value: opk::ClassificationT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            candidates: value
                .candidates
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One classification payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct Classifications {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub classifications: Option<Vec<Classification>>,
    pub person_presence: Option<Vec<PersonPresence>>,
}

impl From<opk::ClassificationsT> for Classifications {
    fn from(value: opk::ClassificationsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            classifications: value
                .classifications
                .map(|nested| nested.into_iter().map(Into::into).collect()),
            person_presence: value
                .person_presence
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// Person-presence probabilities associated with one object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct PersonPresence {
    pub object: Option<ObjectMetadata>,
    pub yes_confidence: f32,
    pub no_confidence: f32,
}

impl From<opk::PersonPresenceT> for PersonPresence {
    fn from(value: opk::PersonPresenceT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            yes_confidence: value.yes_confidence,
            no_confidence: value.no_confidence,
        }
    }
}
