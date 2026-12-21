// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

pub use crate::model_result_types::{
    AudioFrameContext, BitmapData, BoundingBox, BoxDetection, Classification,
    ClassificationCandidate, ClassificationKind, Classifications, CoordinateUnits, ImageSpace,
    InstanceSegmentationMask, LayerInfo, ObjectEmbedding, ObjectTrack, ObjectTracks,
    PersonPresence, PersonPresenceResult, PersonPresences, Point2d, SegmentationMask,
    SemanticSegmentationMask, TrackTrace, TurnDetection, VideoFrameContext, VoiceActivityDetection,
};
use open_perception_kit::fb::open_perception_kit::metadata as opk;

/// Metadata shared by result objects.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ObjectMetadata {
    pub id: u64,
    pub parent_id: u64,
    pub creation_timestamp_ns: u64,
}

impl From<opk::ObjectMetaT> for ObjectMetadata {
    fn from(value: opk::ObjectMetaT) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            creation_timestamp_ns: value.creation_ts_ns,
        }
    }
}

/// Component identity attached to a result layer.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ProducerInfo {
    pub instance_id: Option<String>,
    pub component: Option<String>,
    pub implementation: Option<String>,
}

impl From<opk::ProducerInfoT> for ProducerInfo {
    fn from(value: opk::ProducerInfoT) -> Self {
        Self {
            instance_id: value.instance_id,
            component: value.component,
            implementation: value.implementation,
        }
    }
}

impl From<opk::BoxDetectionT> for BoxDetection {
    fn from(value: opk::BoxDetectionT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            bounding_box: value.box_.map(|nested| (*nested).into()),
            confidence: value.confidence,
            class_id: value.class_id,
            text: value.text,
        }
    }
}

/// One object-detector payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct BoxDetections {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub detections: Option<Vec<BoxDetection>>,
}

impl From<opk::BoxDetectionsT> for BoxDetections {
    fn from(value: opk::BoxDetectionsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            detections: value
                .detections
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One frame-context payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct FrameContext {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub video: Option<VideoFrameContext>,
    pub audio: Option<AudioFrameContext>,
}

impl From<opk::FrameContextT> for FrameContext {
    fn from(value: opk::FrameContextT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            video: value.video.map(|nested| (*nested).into()),
            audio: value.audio.map(|nested| (*nested).into()),
        }
    }
}

/// One object-embeddings payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ObjectEmbeddings {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub embeddings: Option<Vec<ObjectEmbedding>>,
}

impl From<opk::ObjectEmbeddingsT> for ObjectEmbeddings {
    fn from(value: opk::ObjectEmbeddingsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            embeddings: value
                .embeddings
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One segmentation-masks payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct SegmentationMasks {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub masks: Option<Vec<SegmentationMask>>,
}

impl From<opk::SegmentationMasksT> for SegmentationMasks {
    fn from(value: opk::SegmentationMasksT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            masks: value
                .masks
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One track-traces payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TrackTraces {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub traces: Option<Vec<TrackTrace>>,
}

impl From<opk::TrackTracesT> for TrackTraces {
    fn from(value: opk::TrackTracesT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            traces: value
                .traces
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One SemanticSegmentationMasks payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct SemanticSegmentationMasks {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub masks: Option<Vec<SemanticSegmentationMask>>,
}

impl From<opk::SemanticSegmentationMasksT> for SemanticSegmentationMasks {
    fn from(value: opk::SemanticSegmentationMasksT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            masks: value
                .masks
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One InstanceSegmentationMasks payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct InstanceSegmentationMasks {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub masks: Option<Vec<InstanceSegmentationMask>>,
}

impl From<opk::InstanceSegmentationMasksT> for InstanceSegmentationMasks {
    fn from(value: opk::InstanceSegmentationMasksT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            masks: value
                .masks
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One VoiceActivityDetections payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct VoiceActivityDetections {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub detections: Option<Vec<VoiceActivityDetection>>,
}

impl From<opk::VoiceActivityDetectionsT> for VoiceActivityDetections {
    fn from(value: opk::VoiceActivityDetectionsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            detections: value
                .detections
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One TurnDetections payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TurnDetections {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub detections: Option<Vec<TurnDetection>>,
}

impl From<opk::TurnDetectionsT> for TurnDetections {
    fn from(value: opk::TurnDetectionsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            detections: value
                .detections
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}
