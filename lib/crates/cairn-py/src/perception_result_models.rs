// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use cairn::perception::result as model;
use pyo3::types::{PyModule, PyModuleMethods};
use pyo3::{Bound, PyResult, pyclass};
use pyo3_stub_gen::derive::gen_stub_pyclass;

use crate::perception_result_model_types as types;

use types::{
    PyAudioFrameContext, PyBitmapData, PyBoundingBox, PyBoxDetection, PyClassification,
    PyClassificationCandidate, PyInstanceSegmentationMask, PyLayerInfo, PyObjectEmbedding,
    PyObjectTrack, PyPersonPresence, PyPoint2d, PySegmentationMask, PySemanticSegmentationMask,
    PyTrackTrace, PyTurnDetection, PyVideoFrameContext, PyVoiceActivityDetection,
};
pub(super) use types::{
    PyAudioWindows, PyCameraContacts, PyClassifications, PyGazeMeasurements, PyObjectTracks,
    PyPerformanceMeasurements, PyPersonPresences, PyPitchEstimates,
};

/// Metadata shared by result objects.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ObjectMetadata"
)]
#[derive(Clone)]
pub(super) struct PyObjectMetadata {
    /// Object identifier.
    id: u64,
    /// Parent object identifier.
    parent_id: u64,
    /// Object creation timestamp in nanoseconds.
    creation_timestamp_ns: u64,
}

impl From<model::ObjectMetadata> for PyObjectMetadata {
    fn from(value: model::ObjectMetadata) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            creation_timestamp_ns: value.creation_timestamp_ns,
        }
    }
}

/// Component identity attached to a result layer.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ProducerInfo"
)]
#[derive(Clone)]
pub(super) struct PyProducerInfo {
    /// Producer instance identifier.
    instance_id: Option<String>,
    /// Producer component name.
    component: Option<String>,
    /// Producer implementation name.
    implementation: Option<String>,
}

impl From<model::ProducerInfo> for PyProducerInfo {
    fn from(value: model::ProducerInfo) -> Self {
        let model::ProducerInfo {
            instance_id,
            component,
            implementation,
        } = value;

        Self {
            instance_id,
            component,
            implementation,
        }
    }
}

/// One object-detector payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "BoxDetections"
)]
#[derive(Clone)]
pub(super) struct PyBoxDetections {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Detected objects.
    detections: Option<Vec<PyBoxDetection>>,
}

impl From<model::BoxDetections> for PyBoxDetections {
    fn from(value: model::BoxDetections) -> Self {
        let model::BoxDetections {
            schema_major,
            schema_minor,
            layer,
            detections,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            detections: detections.map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One frame-context payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "FrameContext"
)]
#[derive(Clone)]
pub(super) struct PyFrameContext {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Video frame geometry.
    video: Option<PyVideoFrameContext>,
    /// Audio frame geometry.
    audio: Option<PyAudioFrameContext>,
}

impl From<model::FrameContext> for PyFrameContext {
    fn from(value: model::FrameContext) -> Self {
        let model::FrameContext {
            schema_major,
            schema_minor,
            layer,
            video,
            audio,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            video: video.map(Into::into),
            audio: audio.map(Into::into),
        }
    }
}

/// One object-embeddings payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "ObjectEmbeddings"
)]
#[derive(Clone)]
pub(super) struct PyObjectEmbeddings {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Object embedding vectors.
    embeddings: Option<Vec<PyObjectEmbedding>>,
}

impl From<model::ObjectEmbeddings> for PyObjectEmbeddings {
    fn from(value: model::ObjectEmbeddings) -> Self {
        let model::ObjectEmbeddings {
            schema_major,
            schema_minor,
            layer,
            embeddings,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            embeddings: embeddings.map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One segmentation-masks payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "SegmentationMasks"
)]
#[derive(Clone)]
pub(super) struct PySegmentationMasks {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Object segmentation masks.
    masks: Option<Vec<PySegmentationMask>>,
}

impl From<model::SegmentationMasks> for PySegmentationMasks {
    fn from(value: model::SegmentationMasks) -> Self {
        let model::SegmentationMasks {
            schema_major,
            schema_minor,
            layer,
            masks,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            masks: masks.map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One track-traces payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TrackTraces"
)]
#[derive(Clone)]
pub(super) struct PyTrackTraces {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Tracked-object paths.
    traces: Option<Vec<PyTrackTrace>>,
}

impl From<model::TrackTraces> for PyTrackTraces {
    fn from(value: model::TrackTraces) -> Self {
        let model::TrackTraces {
            schema_major,
            schema_minor,
            layer,
            traces,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            traces: traces.map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One SemanticSegmentationMasks payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "SemanticSegmentationMasks"
)]
#[derive(Clone)]
pub(super) struct PySemanticSegmentationMasks {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Results in payload order.
    masks: Option<Vec<PySemanticSegmentationMask>>,
}

impl From<model::SemanticSegmentationMasks> for PySemanticSegmentationMasks {
    fn from(value: model::SemanticSegmentationMasks) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            masks: value
                .masks
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One InstanceSegmentationMasks payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "InstanceSegmentationMasks"
)]
#[derive(Clone)]
pub(super) struct PyInstanceSegmentationMasks {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Results in payload order.
    masks: Option<Vec<PyInstanceSegmentationMask>>,
}

impl From<model::InstanceSegmentationMasks> for PyInstanceSegmentationMasks {
    fn from(value: model::InstanceSegmentationMasks) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            masks: value
                .masks
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One VoiceActivityDetections payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "VoiceActivityDetections"
)]
#[derive(Clone)]
pub(super) struct PyVoiceActivityDetections {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Results in payload order.
    detections: Option<Vec<PyVoiceActivityDetection>>,
}

impl From<model::VoiceActivityDetections> for PyVoiceActivityDetections {
    fn from(value: model::VoiceActivityDetections) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            detections: value
                .detections
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// One TurnDetections payload.
#[gen_stub_pyclass]
#[pyclass(
    frozen,
    get_all,
    skip_from_py_object,
    module = "cairn.perception",
    name = "TurnDetections"
)]
#[derive(Clone)]
pub(super) struct PyTurnDetections {
    /// Payload schema major version.
    schema_major: u16,
    /// Payload schema minor version.
    schema_minor: u16,
    /// Metadata for the layer that produced the payload.
    layer: Option<PyLayerInfo>,
    /// Results in payload order.
    detections: Option<Vec<PyTurnDetection>>,
}

impl From<model::TurnDetections> for PyTurnDetections {
    fn from(value: model::TurnDetections) -> Self {
        Self {
            schema_major: value.schema_major,
            schema_minor: value.schema_minor,
            layer: value.layer.map(Into::into),
            detections: value
                .detections
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyObjectMetadata>()?;
    module.add_class::<PyProducerInfo>()?;
    module.add_class::<PyLayerInfo>()?;
    module.add_class::<types::PyImageSpace>()?;
    module.add_class::<types::PyCoordinateUnits>()?;
    module.add_class::<types::PyPersonPresenceResult>()?;
    module.add_class::<PyPersonPresences>()?;
    module.add_class::<types::PyClassificationKind>()?;
    module.add_class::<types::PyBitmapEncoding>()?;
    module.add_class::<types::PyEmbeddingMetric>()?;
    module.add_class::<types::PyOpacityMeaning>()?;
    module.add_class::<types::PyTrackAssociationKind>()?;
    module.add_class::<types::PyTrackObservationState>()?;
    module.add_class::<types::PyTrackingTimeSource>()?;
    module.add_class::<types::PyEmbeddingSpace>()?;
    module.add_class::<types::PyTrackIdentity>()?;
    module.add_class::<types::PyTrackAssociation>()?;
    module.add_class::<types::PyTrackingSample>()?;
    module.add_class::<types::PyFrameRate>()?;
    module.add_class::<types::PyScopeTiming>()?;
    module.add_class::<PyPerformanceMeasurements>()?;
    module.add_class::<types::PyCameraContactResult>()?;
    module.add_class::<types::PyCameraContact>()?;
    module.add_class::<PyCameraContacts>()?;
    module.add_class::<types::PyGazeAngles>()?;
    module.add_class::<types::PyGazeMeasurement>()?;
    module.add_class::<PyGazeMeasurements>()?;
    module.add_class::<types::PyAudioWindow>()?;
    module.add_class::<PyAudioWindows>()?;
    module.add_class::<types::PyPitchEstimate>()?;
    module.add_class::<PyPitchEstimates>()?;
    module.add_class::<PyBoundingBox>()?;
    module.add_class::<PyPoint2d>()?;
    module.add_class::<PyBitmapData>()?;
    module.add_class::<PyBoxDetection>()?;
    module.add_class::<PyBoxDetections>()?;
    module.add_class::<PyClassificationCandidate>()?;
    module.add_class::<PyClassification>()?;
    module.add_class::<PyPersonPresence>()?;
    module.add_class::<PyClassifications>()?;
    module.add_class::<PyVideoFrameContext>()?;
    module.add_class::<PyAudioFrameContext>()?;
    module.add_class::<PyFrameContext>()?;
    module.add_class::<PyObjectEmbedding>()?;
    module.add_class::<PyObjectEmbeddings>()?;
    module.add_class::<PyObjectTrack>()?;
    module.add_class::<PyObjectTracks>()?;
    module.add_class::<PySegmentationMask>()?;
    module.add_class::<PySegmentationMasks>()?;
    module.add_class::<PyTrackTrace>()?;
    module.add_class::<PyTrackTraces>()?;
    module.add_class::<PySemanticSegmentationMask>()?;
    module.add_class::<PyInstanceSegmentationMask>()?;
    module.add_class::<PyVoiceActivityDetection>()?;
    module.add_class::<PyTurnDetection>()?;
    module.add_class::<PySemanticSegmentationMasks>()?;
    module.add_class::<PyInstanceSegmentationMasks>()?;
    module.add_class::<PyVoiceActivityDetections>()?;
    module.add_class::<PyTurnDetections>()?;
    Ok(())
}
