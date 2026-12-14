// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use cairn::perception::result as model;
use pyo3::pyclass;
use pyo3_stub_gen::derive::gen_stub_pyclass;
use pyo3_stub_gen::derive::gen_stub_pyclass_complex_enum;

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
