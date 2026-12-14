// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use cairn::perception::result as model;
use pyo3::pyclass;
use pyo3_stub_gen::derive::gen_stub_pyclass;

use crate::perception_result_models::{PyObjectMetadata, PyProducerInfo};

/// Metadata describing the layer that produced a result.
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
    /// Inference engine name.
    engine: Option<String>,
    /// Model name.
    model: Option<String>,
    /// Producer-defined layer tags.
    tags: Option<String>,
    /// Identifier of the inference element.
    infer_element_id: Option<String>,
    /// Label family emitted by the model.
    label_family: Option<String>,
    /// Layer content type.
    content_type: Option<String>,
    /// Layer compositing mode.
    compositing_mode: Option<String>,
    /// Identity of the component that produced the layer.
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
            content_type: value.content_type,
            compositing_mode: value.compositing_mode,
            producer: value.producer.map(Into::into),
        }
    }
}

/// Axis-aligned bounding box.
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
    /// Horizontal coordinate.
    x: f32,
    /// Vertical coordinate.
    y: f32,
    /// Width.
    width: f32,
    /// Height.
    height: f32,
}

impl From<model::BoundingBox> for PyBoundingBox {
    fn from(value: model::BoundingBox) -> Self {
        let model::BoundingBox {
            x,
            y,
            width,
            height,
            ..
        } = value;

        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// One detected object.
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
    /// Metadata for the associated object.
    object: Option<PyObjectMetadata>,
    /// Bounding box for the object.
    bounding_box: Option<PyBoundingBox>,
    /// Confidence score.
    confidence: f32,
    /// Numeric class identifier.
    class_id: i32,
    /// Human-readable class label.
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
    confidence: f32,
    /// Numeric class identifier.
    class_id: i32,
    /// Human-readable class label.
    text: Option<String>,
    /// Horizontal coordinate.
    x: f32,
    /// Vertical coordinate.
    y: f32,
    /// Width.
    width: f32,
    /// Height.
    height: f32,
}

impl From<model::ClassificationCandidate> for PyClassificationCandidate {
    fn from(value: model::ClassificationCandidate) -> Self {
        let model::ClassificationCandidate {
            confidence,
            class_id,
            text,
            x,
            y,
            width,
            height,
        } = value;

        Self {
            confidence,
            class_id,
            text,
            x,
            y,
            width,
            height,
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
}

impl From<model::Classification> for PyClassification {
    fn from(value: model::Classification) -> Self {
        let model::Classification { object, candidates } = value;

        Self {
            object: object.map(Into::into),
            candidates: candidates.map(|nested| nested.into_iter().map(Into::into).collect()),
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
    /// Person-presence classifications.
    person_presence: Option<Vec<PyPersonPresence>>,
}

impl From<model::Classifications> for PyClassifications {
    fn from(value: model::Classifications) -> Self {
        let model::Classifications {
            schema_major,
            schema_minor,
            layer,
            classifications,
            person_presence,
        } = value;

        Self {
            schema_major,
            schema_minor,
            layer: layer.map(Into::into),
            classifications: classifications
                .map(|nested| nested.into_iter().map(Into::into).collect()),
            person_presence: person_presence
                .map(|nested| nested.into_iter().map(Into::into).collect()),
        }
    }
}

/// Person-presence probabilities associated with one object.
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
    /// Confidence that the object represents a person.
    yes_confidence: f32,
    /// Confidence that the object does not represent a person.
    no_confidence: f32,
}

impl From<model::PersonPresence> for PyPersonPresence {
    fn from(value: model::PersonPresence) -> Self {
        Self {
            object: value.object.map(Into::into),
            yes_confidence: value.yes_confidence,
            no_confidence: value.no_confidence,
        }
    }
}
