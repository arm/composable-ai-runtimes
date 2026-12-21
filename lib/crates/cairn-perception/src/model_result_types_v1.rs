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

pub use opk::{
    BitmapEncoding, EmbeddingMetric, OpacityMeaning, TrackAssociationKind, TrackObservationState,
    TrackingTimeSource,
};

/// Two-dimensional point in a tracked path.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct Point2d {
    pub x: f32,
    pub y: f32,
    pub sample: Option<TrackingSample>,
}

impl From<opk::TrackTracePointT> for Point2d {
    fn from(value: opk::TrackTracePointT) -> Self {
        Self {
            x: value.x,
            y: value.y,
            sample: value.sample.map(|nested| (*nested).into()),
        }
    }
}

/// Bitmap carried by a segmentation result.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct BitmapData {
    pub width: u32,
    pub height: u32,
    pub encoding: BitmapEncoding,
    pub pixels: Option<Vec<u8>>,
    pub space: Option<ImageSpace>,
}

impl From<opk::BitmapDataT> for BitmapData {
    fn from(value: opk::BitmapDataT) -> Self {
        Self {
            width: value.width,
            height: value.height,
            encoding: value.encoding,
            pixels: value.pixels,
            space: value.space.map(|nested| (*nested).into()),
        }
    }
}

/// Video geometry associated with an input frame.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct VideoFrameContext {
    pub object: Option<ObjectMetadata>,
    pub original_width: u64,
    pub original_height: u64,
    pub presentation_timestamp_ns: Option<u64>,
}

impl From<opk::VideoFrameContextT> for VideoFrameContext {
    fn from(value: opk::VideoFrameContextT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            original_width: value.original_width,
            original_height: value.original_height,
            presentation_timestamp_ns: value.presentation_ts_ns,
        }
    }
}

/// Audio geometry associated with an input frame.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct AudioFrameContext {
    pub object: Option<ObjectMetadata>,
    pub original_channels: u64,
    pub original_frequency: u64,
    pub original_sample_count: u64,
    pub cut_left_sample_count: u64,
    pub cut_right_sample_count: u64,
    pub presentation_timestamp_ns: Option<u64>,
}

impl From<opk::AudioFrameContextT> for AudioFrameContext {
    fn from(value: opk::AudioFrameContextT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            original_channels: value.original_channels,
            original_frequency: value.original_frequency,
            original_sample_count: value.original_sample_count,
            cut_left_sample_count: value.cut_left_sample_count,
            cut_right_sample_count: value.cut_right_sample_count,
            presentation_timestamp_ns: value.presentation_ts_ns,
        }
    }
}

/// Embedding-space metadata for a vector.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct EmbeddingSpace {
    pub id: Option<String>,
    pub dimensions: u32,
    pub metric: EmbeddingMetric,
}

impl From<opk::EmbeddingSpaceT> for EmbeddingSpace {
    fn from(value: opk::EmbeddingSpaceT) -> Self {
        Self {
            id: value.id,
            dimensions: value.dimensions,
            metric: value.metric,
        }
    }
}

/// Embedding vector associated with one object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ObjectEmbedding {
    pub object: Option<ObjectMetadata>,
    pub values: Option<Vec<f32>>,
    pub space: Option<EmbeddingSpace>,
    pub subject_id: Option<u64>,
}

impl From<opk::ObjectEmbeddingT> for ObjectEmbedding {
    fn from(value: opk::ObjectEmbeddingT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            values: value.values,
            space: value.space.map(|nested| (*nested).into()),
            subject_id: value.subject_id,
        }
    }
}

/// Stable tracker identity for a tracked object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TrackIdentity {
    pub tracker_id: Option<String>,
    pub session_id: Option<String>,
    pub track_id: u64,
}

impl From<opk::TrackIdentityT> for TrackIdentity {
    fn from(value: opk::TrackIdentityT) -> Self {
        Self {
            tracker_id: value.tracker_id,
            session_id: value.session_id,
            track_id: value.track_id,
        }
    }
}

/// Association information for a tracked observation.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TrackAssociation {
    pub kind: TrackAssociationKind,
    pub score: Option<f32>,
}

impl From<opk::TrackAssociationT> for TrackAssociation {
    fn from(value: opk::TrackAssociationT) -> Self {
        Self {
            kind: value.kind,
            score: value.score,
        }
    }
}

/// Timing and state of a tracker observation.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TrackingSample {
    pub frame_index: u64,
    pub elapsed_ms: f64,
    pub time_source: TrackingTimeSource,
    pub state: TrackObservationState,
}

impl From<opk::TrackingSampleT> for TrackingSample {
    fn from(value: opk::TrackingSampleT) -> Self {
        Self {
            frame_index: value.frame_index,
            elapsed_ms: value.elapsed_ms,
            time_source: value.time_source,
            state: value.state,
        }
    }
}

/// One tracked object.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ObjectTrack {
    pub object: Option<ObjectMetadata>,
    pub source_id: Option<u64>,
    pub identity: Option<TrackIdentity>,
    pub bounding_box: Option<BoundingBox>,
    pub source_confidence: Option<f32>,
    pub class_id: Option<u32>,
    pub text: Option<String>,
    pub association: Option<TrackAssociation>,
    pub sample: Option<TrackingSample>,
    pub source_frame_index: Option<u64>,
}

impl From<opk::ObjectTrackT> for ObjectTrack {
    fn from(value: opk::ObjectTrackT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            source_id: value.source_id,
            identity: value.identity.map(|nested| (*nested).into()),
            bounding_box: value.box_.map(|nested| (*nested).into()),
            source_confidence: value.source_confidence,
            class_id: value.class_id,
            text: value.text,
            association: value.association.map(|nested| (*nested).into()),
            sample: value.sample.map(|nested| (*nested).into()),
            source_frame_index: value.source_frame_index,
        }
    }
}

/// One object-tracks payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ObjectTracks {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub tracks: Option<Vec<ObjectTrack>>,
    pub display_identity: bool,
}

impl From<opk::ObjectTracksT> for ObjectTracks {
    fn from(value: opk::ObjectTracksT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            tracks: value
                .tracks
                .map(|items| items.into_iter().map(Into::into).collect()),
            display_identity: value.display_identity,
        }
    }
}

/// Measured rate of an inference stream.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct FrameRate {
    pub fps: Option<f64>,
}

impl From<opk::FrameRateT> for FrameRate {
    fn from(value: opk::FrameRateT) -> Self {
        Self { fps: value.fps }
    }
}

/// Timing statistics for one named scope.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct ScopeTiming {
    pub name: Option<String>,
    pub mean_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub scope_id: Option<String>,
}

impl From<opk::ScopeTimingT> for ScopeTiming {
    fn from(value: opk::ScopeTimingT) -> Self {
        Self {
            name: value.name,
            mean_ms: value.mean_ms,
            p95_ms: value.p95_ms,
            scope_id: value.scope_id,
        }
    }
}

/// One performance-measurements payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct PerformanceMeasurements {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub pixel_format: Option<String>,
    pub timings: Option<Vec<ScopeTiming>>,
    pub frame_rate: Option<FrameRate>,
    pub producer: Option<ProducerInfo>,
}

impl From<opk::PerformanceMeasurementsT> for PerformanceMeasurements {
    fn from(value: opk::PerformanceMeasurementsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            pixel_format: value.pixel_format,
            timings: value
                .timings
                .map(|items| items.into_iter().map(Into::into).collect()),
            frame_rate: value.frame_rate.map(|nested| (*nested).into()),
            producer: value.producer.map(|nested| (*nested).into()),
        }
    }
}

/// One object segmentation mask.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct SegmentationMask {
    pub object: Option<ObjectMetadata>,
    pub bitmap: Option<BitmapData>,
    pub meaning: OpacityMeaning,
}

impl From<opk::SegmentationMaskT> for SegmentationMask {
    fn from(value: opk::SegmentationMaskT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            bitmap: value.bitmap.map(|nested| (*nested).into()),
            meaning: value.meaning,
        }
    }
}

/// One tracked object's path.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TrackTrace {
    pub object: Option<ObjectMetadata>,
    pub identity: Option<TrackIdentity>,
    pub points: Option<Vec<Point2d>>,
    pub space: Option<ImageSpace>,
}

impl From<opk::TrackTraceT> for TrackTrace {
    fn from(value: opk::TrackTraceT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            identity: value.identity.map(|nested| (*nested).into()),
            points: value
                .points
                .map(|items| items.into_iter().map(Into::into).collect()),
            space: value.space.map(|nested| (*nested).into()),
        }
    }
}

/// One semantic segmentation mask.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct SemanticSegmentationMask {
    pub object: Option<ObjectMetadata>,
    pub bitmap: Option<BitmapData>,
    pub label_set: Option<String>,
    pub void_value: Option<u32>,
}

impl From<opk::SemanticSegmentationMaskT> for SemanticSegmentationMask {
    fn from(value: opk::SemanticSegmentationMaskT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            bitmap: value.bitmap.map(|nested| (*nested).into()),
            label_set: value.label_set,
            void_value: value.void_value,
        }
    }
}

/// One instance segmentation mask.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct InstanceSegmentationMask {
    pub object: Option<ObjectMetadata>,
    pub bitmap: Option<BitmapData>,
    pub class_id: Option<u32>,
    pub confidence: Option<f32>,
    pub bounding_box: Option<BoundingBox>,
    pub label_set: Option<String>,
}

impl From<opk::InstanceSegmentationMaskT> for InstanceSegmentationMask {
    fn from(value: opk::InstanceSegmentationMaskT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            bitmap: value.bitmap.map(|nested| (*nested).into()),
            class_id: value.class_id,
            confidence: value.confidence,
            bounding_box: value.box_.map(|nested| (*nested).into()),
            label_set: value.label_set,
        }
    }
}

/// One speech inference window.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct VoiceActivityDetection {
    pub object: Option<ObjectMetadata>,
    pub speech_probability: Option<f32>,
    pub speech_active: Option<bool>,
    pub window_start_sample: u64,
    pub window_end_sample: u64,
    pub window_start_timestamp_ns: Option<u64>,
    pub window_end_timestamp_ns: Option<u64>,
    pub discontinuity: bool,
}

impl From<opk::VoiceActivityDetectionT> for VoiceActivityDetection {
    fn from(value: opk::VoiceActivityDetectionT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            speech_probability: value.speech_probability,
            speech_active: value.speech_active,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_ts_ns,
            window_end_timestamp_ns: value.window_end_ts_ns,
            discontinuity: value.discontinuity,
        }
    }
}

/// One model turn assessment, not a conversation-controller decision.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct TurnDetection {
    pub object: Option<ObjectMetadata>,
    pub turn_probability: Option<f32>,
    pub turn_complete: Option<bool>,
    pub window_start_sample: u64,
    pub window_end_sample: u64,
    pub window_start_timestamp_ns: Option<u64>,
    pub window_end_timestamp_ns: Option<u64>,
    pub discontinuity: bool,
}

impl From<opk::TurnDetectionT> for TurnDetection {
    fn from(value: opk::TurnDetectionT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            turn_probability: value.turn_probability,
            turn_complete: value.turn_complete,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_ts_ns,
            window_end_timestamp_ns: value.window_end_ts_ns,
            discontinuity: value.discontinuity,
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// An audio window's source identity, sample range, and timestamps.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct AudioWindow {
    pub object: Option<ObjectMetadata>,
    pub source_id: Option<String>,
    pub session_id: Option<String>,
    pub segment_index: u64,
    pub sample_rate_hz: u32,
    pub window_start_sample: u64,
    pub window_end_sample: u64,
    pub window_start_timestamp_ns: Option<u64>,
    pub window_end_timestamp_ns: Option<u64>,
    pub discontinuity: bool,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<opk::AudioWindowT> for AudioWindow {
    fn from(value: opk::AudioWindowT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            source_id: value.source_id,
            session_id: value.session_id,
            segment_index: value.segment_index,
            sample_rate_hz: value.sample_rate_hz,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_ts_ns,
            window_end_timestamp_ns: value.window_end_ts_ns,
            discontinuity: value.discontinuity,
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// One audio-windows payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct AudioWindows {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub windows: Option<Vec<AudioWindow>>,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<opk::AudioWindowsT> for AudioWindows {
    fn from(value: opk::AudioWindowsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            windows: value
                .windows
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

/// Camera-contact decision and optional model confidence.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct CameraContactResult {
    pub in_contact: bool,
    pub confidence: Option<f32>,
    pub model_class_index: Option<u32>,
}

impl From<opk::CameraContactResultT> for CameraContactResult {
    fn from(value: opk::CameraContactResultT) -> Self {
        Self {
            in_contact: value.in_contact,
            confidence: value.confidence,
            model_class_index: value.model_class_index,
        }
    }
}

/// Camera-contact observation for a subject.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct CameraContact {
    pub object: Option<ObjectMetadata>,
    pub result: Option<CameraContactResult>,
    pub subject_id: Option<u64>,
}

impl From<opk::CameraContactT> for CameraContact {
    fn from(value: opk::CameraContactT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            result: value.result.map(|nested| (*nested).into()),
            subject_id: value.subject_id,
        }
    }
}

/// One camera-contacts payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct CameraContacts {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub contacts: Option<Vec<CameraContact>>,
}

impl From<opk::CameraContactsT> for CameraContacts {
    fn from(value: opk::CameraContactsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            contacts: value
                .contacts
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

/// Yaw and pitch measured in degrees.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct GazeAngles {
    pub yaw_degrees: f32,
    pub pitch_degrees: f32,
}

impl From<opk::GazeAnglesT> for GazeAngles {
    fn from(value: opk::GazeAnglesT) -> Self {
        Self {
            yaw_degrees: value.yaw_degrees,
            pitch_degrees: value.pitch_degrees,
        }
    }
}

/// Gaze measurement associated with one subject.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct GazeMeasurement {
    pub object: Option<ObjectMetadata>,
    pub subject_id: Option<u64>,
    pub angles: Option<GazeAngles>,
    pub confidence: Option<f32>,
}

impl From<opk::GazeMeasurementT> for GazeMeasurement {
    fn from(value: opk::GazeMeasurementT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            subject_id: value.subject_id,
            angles: value.angles.map(|nested| (*nested).into()),
            confidence: value.confidence,
        }
    }
}

/// One gaze-measurements payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct GazeMeasurements {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub measurements: Option<Vec<GazeMeasurement>>,
}

impl From<opk::GazeMeasurementsT> for GazeMeasurements {
    fn from(value: opk::GazeMeasurementsT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            measurements: value
                .measurements
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// Estimated pitch for an audio window.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct PitchEstimate {
    pub object: Option<ObjectMetadata>,
    pub frequency_hz: Option<f32>,
    pub periodicity: Option<f32>,
    pub voiced: Option<bool>,
    pub window_start_sample: u64,
    pub window_end_sample: u64,
    pub window_start_timestamp_ns: Option<u64>,
    pub window_end_timestamp_ns: Option<u64>,
    pub discontinuity: bool,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<opk::PitchEstimateT> for PitchEstimate {
    fn from(value: opk::PitchEstimateT) -> Self {
        Self {
            object: value.object.map(|nested| (*nested).into()),
            frequency_hz: value.frequency_hz,
            periodicity: value.periodicity,
            voiced: value.voiced,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_ts_ns,
            window_end_timestamp_ns: value.window_end_ts_ns,
            discontinuity: value.discontinuity,
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// One pitch-estimates payload.
#[allow(missing_docs)]
#[derive(Debug)]
pub struct PitchEstimates {
    pub schema_major: u16,
    pub schema_minor: u16,
    pub layer: Option<LayerInfo>,
    pub estimates: Option<Vec<PitchEstimate>>,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<opk::PitchEstimatesT> for PitchEstimates {
    fn from(value: opk::PitchEstimatesT) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(|nested| (*nested).into()),
            estimates: value
                .estimates
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}
