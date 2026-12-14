// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use open_perception_kit_v1::fb::open_perception_kit::metadata as opk;

use crate::model_result::{ObjectMetadata, ProducerInfo};

#[allow(missing_docs)]
#[derive(Debug)]
pub struct LayerInfo {
    pub engine: Option<String>,
    pub model: Option<String>,
    pub tags: Option<String>,
    pub infer_element_id: Option<String>,
    pub label_family: Option<String>,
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
            compositing_mode: value.compositing_mode,
            producer: value.producer.map(|nested| (*nested).into()),
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct ImageSpace {
    pub frame_id: u64,
    pub width: u32,
    pub height: u32,
    pub origin_x: f64,
    pub origin_y: f64,
    pub extent_width: f64,
    pub extent_height: f64,
}

impl From<opk::ImageSpaceT> for ImageSpace {
    fn from(value: opk::ImageSpaceT) -> Self {
        Self {
            frame_id: value.frame_id,
            width: value.width,
            height: value.height,
            origin_x: value.origin_x,
            origin_y: value.origin_y,
            extent_width: value.extent_width,
            extent_height: value.extent_height,
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateUnits {
    Pixels,
    Normalized,
    Unknown(u8),
}

impl From<opk::CoordinateUnits> for CoordinateUnits {
    fn from(value: opk::CoordinateUnits) -> Self {
        match value {
            opk::CoordinateUnits::Pixels => Self::Pixels,
            opk::CoordinateUnits::Normalized => Self::Normalized,
            _ => Self::Unknown(value.0),
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub space: Option<ImageSpace>,
    pub units: CoordinateUnits,
}

impl From<opk::BoundingBoxT> for BoundingBox {
    fn from(value: opk::BoundingBoxT) -> Self {
        Self {
            x: value.x,
            y: value.y,
            width: value.width,
            height: value.height,
            space: value.space.map(|nested| (*nested).into()),
            units: value.units.into(),
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct BoxDetection {
    pub object: Option<ObjectMetadata>,
    pub bounding_box: Option<BoundingBox>,
    pub confidence: f32,
    pub class_id: Option<u32>,
    pub text: Option<String>,
}

/// One possible classification result, with an optional confidence score,
/// numeric class identifier, and human-readable label.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ClassificationCandidate {
    pub confidence: Option<f32>,
    pub class_id: Option<u32>,
    pub text: Option<String>,
}

impl From<opk::ClassificationCandidateT> for ClassificationCandidate {
    fn from(value: opk::ClassificationCandidateT) -> Self {
        Self {
            confidence: value.confidence,
            class_id: value.class_id,
            text: value.text,
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassificationKind {
    Unspecified,
    Categorical,
    RecognizedText,
    Unrecognized(u8),
}

impl From<opk::ClassificationKind> for ClassificationKind {
    fn from(value: opk::ClassificationKind) -> Self {
        match value {
            opk::ClassificationKind::Unspecified => Self::Unspecified,
            opk::ClassificationKind::Categorical => Self::Categorical,
            opk::ClassificationKind::RecognizedText => Self::RecognizedText,
            _ => Self::Unrecognized(value.0),
        }
    }
}

/// Classification candidates associated with one object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct Classification {
    pub object: Option<ObjectMetadata>,
    pub candidates: Option<Vec<ClassificationCandidate>>,
    pub label_set: Option<String>,
    pub kind: ClassificationKind,
    pub subject_id: Option<u64>,
}

impl From<opk::ClassificationT> for Classification {
    fn from(value: opk::ClassificationT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            candidates: value
                .candidates
                .map(|nested| nested.into_iter().map(Into::into).collect()),
            label_set: value.label_set,
            kind: value.kind.into(),
            subject_id: value.subject_id,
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
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct PersonPresenceResult {
    pub person_present: bool,
    pub yes_score: Option<f32>,
    pub no_score: Option<f32>,
}

impl From<opk::PersonPresenceResultT> for PersonPresenceResult {
    fn from(value: opk::PersonPresenceResultT) -> Self {
        Self {
            person_present: value.person_present,
            yes_score: value.yes_score,
            no_score: value.no_score,
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct PersonPresence {
    pub object: Option<ObjectMetadata>,
    pub result: Option<PersonPresenceResult>,
    pub subject_id: Option<u64>,
}

impl From<opk::PersonPresenceT> for PersonPresence {
    fn from(value: opk::PersonPresenceT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            result: value.result.map(|nested| (*nested).into()),
            subject_id: value.subject_id,
        }
    }
}

#[allow(missing_docs)]
#[derive(Debug)]
pub struct PersonPresences {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub presences: Option<Vec<PersonPresence>>,
}

impl From<opk::PersonPresencesT> for PersonPresences {
    fn from(value: opk::PersonPresencesT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            presences: value
                .presences
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}
