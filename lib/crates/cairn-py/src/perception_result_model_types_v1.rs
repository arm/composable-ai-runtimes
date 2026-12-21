// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use cairn::perception::result as model;
use pyo3::types::PyBytes;
use pyo3::{Py, Python, pyclass, pymethods};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyclass_complex_enum, gen_stub_pymethods};

use crate::perception_result_models::{PyObjectMetadata, PyProducerInfo};

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "LayerInfo"
)]
#[derive(Clone)]
pub(super) struct PyLayerInfo {
    engine: Option<String>,
    model: Option<String>,
    tags: Option<String>,
    infer_element_id: Option<String>,
    label_family: Option<String>,
    compositing_mode: Option<String>,
    producer: Option<PyProducerInfo>,
}

impl From<model::LayerInfo> for PyLayerInfo {
    fn from(value: model::LayerInfo) -> Self {
        Self {
            engine: value.engine,
            model: value.model,
            tags: value.tags,
            infer_element_id: value.infer_element_id,
            label_family: value.label_family,
            compositing_mode: value.compositing_mode,
            producer: value.producer.map(Into::into),
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ImageSpace"
)]
#[derive(Clone)]
pub(super) struct PyImageSpace {
    frame_id: u64,
    width: u32,
    height: u32,
    origin_x: f64,
    origin_y: f64,
    extent_width: f64,
    extent_height: f64,
}

impl From<model::ImageSpace> for PyImageSpace {
    fn from(value: model::ImageSpace) -> Self {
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

#[gen_stub_pyclass_complex_enum]
#[pyclass(
    frozen,
    skip_from_py_object,
    module = "cairn.perception",
    name = "CoordinateUnits"
)]
#[derive(Clone)]
pub(super) enum PyCoordinateUnits {
    Pixels {},
    Normalized {},
    Unknown { value: u8 },
}

impl From<model::CoordinateUnits> for PyCoordinateUnits {
    fn from(value: model::CoordinateUnits) -> Self {
        match value {
            model::CoordinateUnits::Pixels => Self::Pixels {},
            model::CoordinateUnits::Normalized => Self::Normalized {},
            model::CoordinateUnits::Unknown(value) => Self::Unknown { value },
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "BoundingBox"
)]
#[derive(Clone)]
pub(super) struct PyBoundingBox {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    space: Option<PyImageSpace>,
    units: PyCoordinateUnits,
}

impl From<model::BoundingBox> for PyBoundingBox {
    fn from(value: model::BoundingBox) -> Self {
        Self {
            x: value.x,
            y: value.y,
            width: value.width,
            height: value.height,
            space: value.space.map(Into::into),
            units: value.units.into(),
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "BoxDetection"
)]
#[derive(Clone)]
pub(super) struct PyBoxDetection {
    object: Option<PyObjectMetadata>,
    bounding_box: Option<PyBoundingBox>,
    confidence: f32,
    class_id: Option<u32>,
    text: Option<String>,
}

impl From<model::BoxDetection> for PyBoxDetection {
    fn from(value: model::BoxDetection) -> Self {
        let model::BoxDetection {
            object,
            bounding_box,
            confidence,
            class_id,
            text,
        } = value;

        Self {
            object: object.map(Into::into),
            bounding_box: bounding_box.map(Into::into),
            confidence,
            class_id,
            text,
        }
    }
}

/// Candidate label for a classification.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ClassificationCandidate"
)]
#[derive(Clone)]
pub(super) struct PyClassificationCandidate {
    /// Confidence score.
    confidence: Option<f32>,
    /// Numeric class identifier.
    class_id: Option<u32>,
    /// Human-readable class label.
    text: Option<String>,
}

impl From<model::ClassificationCandidate> for PyClassificationCandidate {
    fn from(value: model::ClassificationCandidate) -> Self {
        Self {
            confidence: value.confidence,
            class_id: value.class_id,
            text: value.text,
        }
    }
}

#[gen_stub_pyclass_complex_enum]
#[pyclass(
    frozen,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ClassificationKind"
)]
#[derive(Clone)]
pub(super) enum PyClassificationKind {
    Unspecified {},
    Categorical {},
    RecognizedText {},
    Unrecognized { value: u8 },
}

impl From<model::ClassificationKind> for PyClassificationKind {
    fn from(value: model::ClassificationKind) -> Self {
        match value {
            model::ClassificationKind::Unspecified => Self::Unspecified {},
            model::ClassificationKind::Categorical => Self::Categorical {},
            model::ClassificationKind::RecognizedText => Self::RecognizedText {},
            model::ClassificationKind::Unrecognized(value) => Self::Unrecognized { value },
        }
    }
}

/// Classification candidates associated with one object.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "Classification"
)]
#[derive(Clone)]
pub(super) struct PyClassification {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Candidate classifications.
    candidates: Option<Vec<PyClassificationCandidate>>,
    label_set: Option<String>,
    kind: PyClassificationKind,
    subject_id: Option<u64>,
}

impl From<model::Classification> for PyClassification {
    fn from(value: model::Classification) -> Self {
        Self {
            object: value.object.map(Into::into),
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
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "Classifications"
)]
#[derive(Clone)]
pub(super) struct PyClassifications {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Object classifications.
    classifications: Option<Vec<PyClassification>>,
}

impl From<model::Classifications> for PyClassifications {
    fn from(value: model::Classifications) -> Self {
        let model::Classifications {
            schema_major,
            schema_minor,
            layer,
            classifications,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            classifications: classifications
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PersonPresenceResult"
)]
#[derive(Clone)]
pub(super) struct PyPersonPresenceResult {
    person_present: bool,
    yes_score: Option<f32>,
    no_score: Option<f32>,
}

impl From<model::PersonPresenceResult> for PyPersonPresenceResult {
    fn from(value: model::PersonPresenceResult) -> Self {
        Self {
            person_present: value.person_present,
            yes_score: value.yes_score,
            no_score: value.no_score,
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PersonPresence"
)]
#[derive(Clone)]
pub(super) struct PyPersonPresence {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    result: Option<PyPersonPresenceResult>,
    subject_id: Option<u64>,
}

impl From<model::PersonPresence> for PyPersonPresence {
    fn from(value: model::PersonPresence) -> Self {
        Self {
            object: value.object.map(Into::into),
            result: value.result.map(Into::into),
            subject_id: value.subject_id,
        }
    }
}

#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PersonPresences"
)]
#[derive(Clone)]
pub(super) struct PyPersonPresences {
    schema_major: u16,
    schema_minor: u16,
    layer: Option<PyLayerInfo>,
    presences: Option<Vec<PyPersonPresence>>,
}

impl From<model::PersonPresences> for PyPersonPresences {
    fn from(value: model::PersonPresences) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            presences: value
                .presences
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// Two-dimensional point.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "Point2d"
)]
#[derive(Clone)]
pub(super) struct PyPoint2d {
    /// Horizontal coordinate.
    x: f32,
    /// Vertical coordinate.
    y: f32,
    /// Timing and state of the corresponding tracker observation.
    sample: Option<PyTrackingSample>,
}

impl From<model::Point2d> for PyPoint2d {
    fn from(value: model::Point2d) -> Self {
        Self {
            x: value.x,
            y: value.y,
            sample: value.sample.map(Into::into),
        }
    }
}

/// Bitmap carried by a segmentation result.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    skip_from_py_object,
    module = "cairn.perception",
    name = "BitmapData"
)]
#[derive(Clone)]
pub(super) struct PyBitmapData {
    /// Width.
    width: u32,
    /// Height.
    height: u32,
    /// Pixel encoding.
    encoding: PyBitmapEncoding,
    /// Raw bitmap bytes.
    pixels: Option<Vec<u8>>,
    /// Coordinate system of the bitmap.
    space: Option<PyImageSpace>,
}

impl From<model::BitmapData> for PyBitmapData {
    fn from(value: model::BitmapData) -> Self {
        Self {
            width: value.width,
            height: value.height,
            encoding: value.encoding.into(),
            pixels: value.pixels,
            space: value.space.map(Into::into),
        }
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyBitmapData {
    /// Bitmap width in pixels.
    #[getter]
    fn width(&self) -> u32 {
        self.width
    }

    /// Bitmap height in pixels.
    #[getter]
    fn height(&self) -> u32 {
        self.height
    }

    /// Pixel encoding.
    #[getter]
    fn encoding(&self) -> PyBitmapEncoding {
        self.encoding.clone()
    }

    /// Raw bitmap bytes.
    #[getter]
    fn pixels(&self, py: Python<'_>) -> Option<Py<PyBytes>> {
        self.pixels
            .as_deref()
            .map(|pixels| PyBytes::new(py, pixels).unbind())
    }

    /// Coordinate system of the bitmap.
    #[getter]
    fn space(&self) -> Option<PyImageSpace> {
        self.space.clone()
    }
}

/// Video geometry associated with an input frame.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "VideoFrameContext"
)]
#[derive(Clone)]
pub(super) struct PyVideoFrameContext {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Original frame width in pixels.
    original_width: u64,
    /// Original frame height in pixels.
    original_height: u64,
    /// Source media timestamp.
    presentation_timestamp_ns: Option<u64>,
}

impl From<model::VideoFrameContext> for PyVideoFrameContext {
    fn from(value: model::VideoFrameContext) -> Self {
        Self {
            object: value.object.map(Into::into),
            original_width: value.original_width,
            original_height: value.original_height,
            presentation_timestamp_ns: value.presentation_timestamp_ns,
        }
    }
}

/// Audio geometry associated with an input frame.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "AudioFrameContext"
)]
#[derive(Clone)]
pub(super) struct PyAudioFrameContext {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Original audio channel count.
    original_channels: u64,
    /// Original audio sampling frequency.
    original_frequency: u64,
    /// Original audio sample count.
    original_sample_count: u64,
    /// Samples removed from the start of the audio.
    cut_left_sample_count: u64,
    /// Samples removed from the end of the audio.
    cut_right_sample_count: u64,
    /// Source media timestamp.
    presentation_timestamp_ns: Option<u64>,
}

impl From<model::AudioFrameContext> for PyAudioFrameContext {
    fn from(value: model::AudioFrameContext) -> Self {
        Self {
            object: value.object.map(Into::into),
            original_channels: value.original_channels,
            original_frequency: value.original_frequency,
            original_sample_count: value.original_sample_count,
            cut_left_sample_count: value.cut_left_sample_count,
            cut_right_sample_count: value.cut_right_sample_count,
            presentation_timestamp_ns: value.presentation_timestamp_ns,
        }
    }
}

/// Embedding vector associated with one object.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ObjectEmbedding"
)]
#[derive(Clone)]
pub(super) struct PyObjectEmbedding {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Embedding vector values.
    values: Option<Vec<f32>>,
    /// Description of the embedding space.
    space: Option<PyEmbeddingSpace>,
    /// Identifier of the embedded subject.
    subject_id: Option<u64>,
}

impl From<model::ObjectEmbedding> for PyObjectEmbedding {
    fn from(value: model::ObjectEmbedding) -> Self {
        Self {
            object: value.object.map(Into::into),
            values: value.values,
            space: value.space.map(Into::into),
            subject_id: value.subject_id,
        }
    }
}

/// One tracked object.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ObjectTrack"
)]
#[derive(Clone)]
pub(super) struct PyObjectTrack {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Identifier of the tracking source.
    source_id: Option<u64>,
    /// Stable identity assigned by the tracker.
    identity: Option<PyTrackIdentity>,
    /// Bounding box for the object.
    bounding_box: Option<PyBoundingBox>,
    /// Confidence reported by the detection source.
    source_confidence: Option<f32>,
    /// Numeric class identifier.
    class_id: Option<u32>,
    /// Human-readable class label.
    text: Option<String>,
    /// Association with the previous observation.
    association: Option<PyTrackAssociation>,
    /// Tracker timing and observation state.
    sample: Option<PyTrackingSample>,
    /// Source frame index.
    source_frame_index: Option<u64>,
}

impl From<model::ObjectTrack> for PyObjectTrack {
    fn from(value: model::ObjectTrack) -> Self {
        Self {
            object: value.object.map(Into::into),
            source_id: value.source_id,
            identity: value.identity.map(Into::into),
            bounding_box: value.bounding_box.map(Into::into),
            source_confidence: value.source_confidence,
            class_id: value.class_id,
            text: value.text,
            association: value.association.map(Into::into),
            sample: value.sample.map(Into::into),
            source_frame_index: value.source_frame_index,
        }
    }
}

/// One object-tracks payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ObjectTracks"
)]
#[derive(Clone)]
pub(super) struct PyObjectTracks {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Tracked objects.
    tracks: Option<Vec<PyObjectTrack>>,
    /// Whether to display tracked identities.
    display_identity: bool,
}

impl From<model::ObjectTracks> for PyObjectTracks {
    fn from(value: model::ObjectTracks) -> Self {
        let model::ObjectTracks {
            schema_major,
            schema_minor,
            layer,
            tracks,
            display_identity,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            tracks: tracks.map(|nested| nested.into_iter().map(Into::into).collect()),
            display_identity,
        }
    }
}

/// One object segmentation mask.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "SegmentationMask"
)]
#[derive(Clone)]
pub(super) struct PySegmentationMask {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Segmentation bitmap.
    bitmap: Option<PyBitmapData>,
    /// Meaning of bitmap opacity values.
    meaning: PyOpacityMeaning,
}

impl From<model::SegmentationMask> for PySegmentationMask {
    fn from(value: model::SegmentationMask) -> Self {
        Self {
            object: value.object.map(Into::into),
            bitmap: value.bitmap.map(Into::into),
            meaning: value.meaning.into(),
        }
    }
}

/// One tracked object's path.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TrackTrace"
)]
#[derive(Clone)]
pub(super) struct PyTrackTrace {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Stable tracker identity.
    identity: Option<PyTrackIdentity>,
    /// Points in the tracked path.
    points: Option<Vec<PyPoint2d>>,
    /// Coordinate system of the trace.
    space: Option<PyImageSpace>,
}

impl From<model::TrackTrace> for PyTrackTrace {
    fn from(value: model::TrackTrace) -> Self {
        Self {
            object: value.object.map(Into::into),
            identity: value.identity.map(Into::into),
            points: value
                .points
                .map(|nested| nested.into_iter().map(Into::into).collect()),
            space: value.space.map(Into::into),
        }
    }
}

/// One semantic segmentation mask.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "SemanticSegmentationMask"
)]
#[derive(Clone)]
pub(super) struct PySemanticSegmentationMask {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Segmentation bitmap.
    bitmap: Option<PyBitmapData>,
    /// Set of semantic labels used by the mask.
    label_set: Option<String>,
    /// Value representing an unlabeled pixel.
    void_value: Option<u32>,
}

impl From<model::SemanticSegmentationMask> for PySemanticSegmentationMask {
    fn from(value: model::SemanticSegmentationMask) -> Self {
        Self {
            object: value.object.map(Into::into),
            bitmap: value.bitmap.map(Into::into),
            label_set: value.label_set,
            void_value: value.void_value,
        }
    }
}

/// One instance segmentation mask.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "InstanceSegmentationMask"
)]
#[derive(Clone)]
pub(super) struct PyInstanceSegmentationMask {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Segmentation bitmap.
    bitmap: Option<PyBitmapData>,
    /// Detected class identifier.
    class_id: Option<u32>,
    /// Confidence score.
    confidence: Option<f32>,
    /// Bounding box of the instance.
    bounding_box: Option<PyBoundingBox>,
    /// Set of class labels used by this mask.
    label_set: Option<String>,
}

impl From<model::InstanceSegmentationMask> for PyInstanceSegmentationMask {
    fn from(value: model::InstanceSegmentationMask) -> Self {
        Self {
            object: value.object.map(Into::into),
            bitmap: value.bitmap.map(Into::into),
            class_id: value.class_id,
            confidence: value.confidence,
            bounding_box: value.bounding_box.map(Into::into),
            label_set: value.label_set,
        }
    }
}

/// One speech inference window.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "VoiceActivityDetection"
)]
#[derive(Clone)]
pub(super) struct PyVoiceActivityDetection {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Model probability.
    speech_probability: Option<f32>,
    /// Speech state after hysteresis and attack/release filtering.
    speech_active: Option<bool>,
    /// First mono 16 kHz sample since the latest reset.
    window_start_sample: u64,
    /// Exclusive end sample since the latest reset.
    window_end_sample: u64,
    /// Source media timestamp; zero is valid and None means unknown.
    window_start_timestamp_ns: Option<u64>,
    /// Exclusive end media timestamp; None means unknown.
    window_end_timestamp_ns: Option<u64>,
    /// First assessment after initialization or a stream discontinuity.
    discontinuity: bool,
}

impl From<model::VoiceActivityDetection> for PyVoiceActivityDetection {
    fn from(value: model::VoiceActivityDetection) -> Self {
        Self {
            object: value.object.map(Into::into),
            speech_probability: value.speech_probability,
            speech_active: value.speech_active,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_timestamp_ns,
            window_end_timestamp_ns: value.window_end_timestamp_ns,
            discontinuity: value.discontinuity,
        }
    }
}

/// One model turn assessment, not a conversation-controller decision.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TurnDetection"
)]
#[derive(Clone)]
pub(super) struct PyTurnDetection {
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Model probability.
    turn_probability: Option<f32>,
    /// Whether the configured model threshold was met.
    turn_complete: Option<bool>,
    /// First mono 16 kHz sample since the latest reset.
    window_start_sample: u64,
    /// Exclusive end sample since the latest reset.
    window_end_sample: u64,
    /// Source media timestamp; zero is valid and None means unknown.
    window_start_timestamp_ns: Option<u64>,
    /// Exclusive end media timestamp; None means unknown.
    window_end_timestamp_ns: Option<u64>,
    /// First assessment after initialization or a stream discontinuity.
    discontinuity: bool,
}

impl From<model::TurnDetection> for PyTurnDetection {
    fn from(value: model::TurnDetection) -> Self {
        Self {
            object: value.object.map(Into::into),
            turn_probability: value.turn_probability,
            turn_complete: value.turn_complete,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_timestamp_ns,
            window_end_timestamp_ns: value.window_end_timestamp_ns,
            discontinuity: value.discontinuity,
        }
    }
}

/// Space and distance metric for an object embedding.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "EmbeddingSpace"
)]
#[derive(Clone)]
pub(super) struct PyEmbeddingSpace {
    id: Option<String>,
    dimensions: u32,
    metric: PyEmbeddingMetric,
}

impl From<model::EmbeddingSpace> for PyEmbeddingSpace {
    fn from(value: model::EmbeddingSpace) -> Self {
        Self {
            id: value.id,
            dimensions: value.dimensions,
            metric: value.metric.into(),
        }
    }
}

/// Stable identity of a tracked object.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TrackIdentity"
)]
#[derive(Clone)]
pub(super) struct PyTrackIdentity {
    tracker_id: Option<String>,
    session_id: Option<String>,
    track_id: u64,
}

impl From<model::TrackIdentity> for PyTrackIdentity {
    fn from(value: model::TrackIdentity) -> Self {
        Self {
            tracker_id: value.tracker_id,
            session_id: value.session_id,
            track_id: value.track_id,
        }
    }
}

/// How a tracked observation was associated with its track.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TrackAssociation"
)]
#[derive(Clone)]
pub(super) struct PyTrackAssociation {
    kind: PyTrackAssociationKind,
    score: Option<f32>,
}

impl From<model::TrackAssociation> for PyTrackAssociation {
    fn from(value: model::TrackAssociation) -> Self {
        Self {
            kind: value.kind.into(),
            score: value.score,
        }
    }
}

/// Timing and state of a tracked observation.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TrackingSample"
)]
#[derive(Clone)]
pub(super) struct PyTrackingSample {
    frame_index: u64,
    elapsed_ms: f64,
    time_source: PyTrackingTimeSource,
    state: PyTrackObservationState,
}

impl From<model::TrackingSample> for PyTrackingSample {
    fn from(value: model::TrackingSample) -> Self {
        Self {
            frame_index: value.frame_index,
            elapsed_ms: value.elapsed_ms,
            time_source: value.time_source.into(),
            state: value.state.into(),
        }
    }
}

/// Measured inference frame rate.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "FrameRate"
)]
#[derive(Clone)]
pub(super) struct PyFrameRate {
    fps: Option<f64>,
}

impl From<model::FrameRate> for PyFrameRate {
    fn from(value: model::FrameRate) -> Self {
        Self { fps: value.fps }
    }
}

/// Timings for one named inference scope.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ScopeTiming"
)]
#[derive(Clone)]
pub(super) struct PyScopeTiming {
    name: Option<String>,
    mean_ms: Option<f64>,
    p95_ms: Option<f64>,
    scope_id: Option<String>,
}

impl From<model::ScopeTiming> for PyScopeTiming {
    fn from(value: model::ScopeTiming) -> Self {
        Self {
            name: value.name,
            mean_ms: value.mean_ms,
            p95_ms: value.p95_ms,
            scope_id: value.scope_id,
        }
    }
}

/// One performance-measurements payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PerformanceMeasurements"
)]
#[derive(Clone)]
pub(super) struct PyPerformanceMeasurements {
    schema_major: u16,
    schema_minor: u16,
    pixel_format: Option<String>,
    timings: Option<Vec<PyScopeTiming>>,
    frame_rate: Option<PyFrameRate>,
    producer: Option<PyProducerInfo>,
}

impl From<model::PerformanceMeasurements> for PyPerformanceMeasurements {
    fn from(value: model::PerformanceMeasurements) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            pixel_format: value.pixel_format,
            timings: value
                .timings
                .map(|nested| nested.into_iter().map(Into::into).collect()),
            frame_rate: value.frame_rate.map(Into::into),
            producer: value.producer.map(Into::into),
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// Source identity, sample range, and timestamps for one audio window.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "AudioWindow"
)]
#[derive(Clone)]
pub(super) struct PyAudioWindow {
    object: Option<PyObjectMetadata>,
    source_id: Option<String>,
    session_id: Option<String>,
    segment_index: u64,
    sample_rate_hz: u32,
    window_start_sample: u64,
    window_end_sample: u64,
    window_start_timestamp_ns: Option<u64>,
    window_end_timestamp_ns: Option<u64>,
    discontinuity: bool,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<model::AudioWindow> for PyAudioWindow {
    fn from(value: model::AudioWindow) -> Self {
        Self {
            object: value.object.map(Into::into),
            source_id: value.source_id,
            session_id: value.session_id,
            segment_index: value.segment_index,
            sample_rate_hz: value.sample_rate_hz,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_timestamp_ns,
            window_end_timestamp_ns: value.window_end_timestamp_ns,
            discontinuity: value.discontinuity,
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// One audio-windows payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "AudioWindows"
)]
#[derive(Clone)]
pub(super) struct PyAudioWindows {
    schema_major: u16,
    schema_minor: u16,
    layer: Option<PyLayerInfo>,
    windows: Option<Vec<PyAudioWindow>>,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<model::AudioWindows> for PyAudioWindows {
    fn from(value: model::AudioWindows) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            windows: value
                .windows
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// Camera-contact decision and model confidence.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "CameraContactResult"
)]
#[derive(Clone)]
pub(super) struct PyCameraContactResult {
    in_contact: bool,
    confidence: Option<f32>,
    model_class_index: Option<u32>,
}

impl From<model::CameraContactResult> for PyCameraContactResult {
    fn from(value: model::CameraContactResult) -> Self {
        Self {
            in_contact: value.in_contact,
            confidence: value.confidence,
            model_class_index: value.model_class_index,
        }
    }
}

/// Camera-contact observation for a subject.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "CameraContact"
)]
#[derive(Clone)]
pub(super) struct PyCameraContact {
    object: Option<PyObjectMetadata>,
    result: Option<PyCameraContactResult>,
    subject_id: Option<u64>,
}

impl From<model::CameraContact> for PyCameraContact {
    fn from(value: model::CameraContact) -> Self {
        Self {
            object: value.object.map(Into::into),
            result: value.result.map(Into::into),
            subject_id: value.subject_id,
        }
    }
}

/// One camera-contacts payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "CameraContacts"
)]
#[derive(Clone)]
pub(super) struct PyCameraContacts {
    schema_major: u16,
    schema_minor: u16,
    layer: Option<PyLayerInfo>,
    contacts: Option<Vec<PyCameraContact>>,
}

impl From<model::CameraContacts> for PyCameraContacts {
    fn from(value: model::CameraContacts) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            contacts: value
                .contacts
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// Yaw and pitch of a gaze measurement in degrees.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "GazeAngles"
)]
#[derive(Clone)]
pub(super) struct PyGazeAngles {
    yaw_degrees: f32,
    pitch_degrees: f32,
}

impl From<model::GazeAngles> for PyGazeAngles {
    fn from(value: model::GazeAngles) -> Self {
        Self {
            yaw_degrees: value.yaw_degrees,
            pitch_degrees: value.pitch_degrees,
        }
    }
}

/// Gaze measurement for one subject.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "GazeMeasurement"
)]
#[derive(Clone)]
pub(super) struct PyGazeMeasurement {
    object: Option<PyObjectMetadata>,
    subject_id: Option<u64>,
    angles: Option<PyGazeAngles>,
    confidence: Option<f32>,
}

impl From<model::GazeMeasurement> for PyGazeMeasurement {
    fn from(value: model::GazeMeasurement) -> Self {
        Self {
            object: value.object.map(Into::into),
            subject_id: value.subject_id,
            angles: value.angles.map(Into::into),
            confidence: value.confidence,
        }
    }
}

/// One gaze-measurements payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "GazeMeasurements"
)]
#[derive(Clone)]
pub(super) struct PyGazeMeasurements {
    schema_major: u16,
    schema_minor: u16,
    layer: Option<PyLayerInfo>,
    measurements: Option<Vec<PyGazeMeasurement>>,
}

impl From<model::GazeMeasurements> for PyGazeMeasurements {
    fn from(value: model::GazeMeasurements) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            measurements: value
                .measurements
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// Estimated pitch for one audio window.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PitchEstimate"
)]
#[derive(Clone)]
pub(super) struct PyPitchEstimate {
    object: Option<PyObjectMetadata>,
    frequency_hz: Option<f32>,
    periodicity: Option<f32>,
    voiced: Option<bool>,
    window_start_sample: u64,
    window_end_sample: u64,
    window_start_timestamp_ns: Option<u64>,
    window_end_timestamp_ns: Option<u64>,
    discontinuity: bool,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<model::PitchEstimate> for PyPitchEstimate {
    fn from(value: model::PitchEstimate) -> Self {
        Self {
            object: value.object.map(Into::into),
            frequency_hz: value.frequency_hz,
            periodicity: value.periodicity,
            voiced: value.voiced,
            window_start_sample: value.window_start_sample,
            window_end_sample: value.window_end_sample,
            window_start_timestamp_ns: value.window_start_timestamp_ns,
            window_end_timestamp_ns: value.window_end_timestamp_ns,
            discontinuity: value.discontinuity,
        }
    }
}

#[cfg(feature = "opk-sdk-v1-2")]
/// One pitch-estimates payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "PitchEstimates"
)]
#[derive(Clone)]
pub(super) struct PyPitchEstimates {
    schema_major: u16,
    schema_minor: u16,
    layer: Option<PyLayerInfo>,
    estimates: Option<Vec<PyPitchEstimate>>,
}

#[cfg(feature = "opk-sdk-v1-2")]
impl From<model::PitchEstimates> for PyPitchEstimates {
    fn from(value: model::PitchEstimates) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            estimates: value
                .estimates
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

// The SDK represents schema enums as u8 newtypes. Preserve unknown wire values
// while presenting named variants to Python callers.
macro_rules! sdk_enum {
    ($name:ident, $python_name:literal, $rust:ty, $($variant:ident),+ $(,)?) => {
        #[gen_stub_pyclass_complex_enum]
        #[pyclass(frozen, skip_from_py_object, module = "cairn.perception", name = $python_name)]
        #[derive(Clone)]
        pub(super) enum $name {
            $($variant {},)+
            Unknown { value: u8 },
        }

        impl From<$rust> for $name {
            fn from(value: $rust) -> Self {
                $(if value == <$rust>::$variant {
                    return Self::$variant {};
                })+
                Self::Unknown { value: value.0 }
            }
        }
    };
}

sdk_enum!(
    PyBitmapEncoding,
    "BitmapEncoding",
    model::BitmapEncoding,
    Unspecified,
    Uint8,
    Uint32LE
);
sdk_enum!(
    PyEmbeddingMetric,
    "EmbeddingMetric",
    model::EmbeddingMetric,
    Unspecified,
    Cosine
);
sdk_enum!(
    PyOpacityMeaning,
    "OpacityMeaning",
    model::OpacityMeaning,
    Unspecified,
    BackgroundOpacity,
    RegionOpacity
);
sdk_enum!(
    PyTrackAssociationKind,
    "TrackAssociationKind",
    model::TrackAssociationKind,
    Unspecified,
    New,
    IoUScore,
    CosineScore,
    Reacquired
);
sdk_enum!(
    PyTrackObservationState,
    "TrackObservationState",
    model::TrackObservationState,
    Unspecified,
    Observed,
    Predicted
);
sdk_enum!(
    PyTrackingTimeSource,
    "TrackingTimeSource",
    model::TrackingTimeSource,
    Unspecified,
    MediaDelta,
    FallbackDelta
);
