// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use bytes::Bytes;
use cairn::perception::PerceptionFrame;
use cairn::perception::result::PerceptionResult;
use numpy::ndarray::ArrayView3;
use numpy::{PyArray3, PyArrayMethods, get_array_module};
use pyo3::exceptions::PyValueError;
use pyo3::types::PyCapsule;
use pyo3::{Py, PyResult, Python, pyclass, pymethods};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

use crate::perception_result::PyPerceptionResult;

fn frame_to_numpy(py: Python<'_>, frame: PerceptionFrame) -> PyResult<(Py<PyArray3<u8>>, String)> {
    let pixel_format = frame.pixel_format().to_owned();
    let shape = (
        frame.height() as usize,
        frame.width() as usize,
        frame.channels() as usize,
    );
    let bytes = Bytes::from_owner(frame);
    let pixels = ArrayView3::from_shape(shape, bytes.as_ref())
        .map_err(|_| PyValueError::new_err("frame dimensions do not match its packed bytes"))?;
    get_array_module(py)?;
    let owner = PyCapsule::new_with_value(py, bytes.clone(), c"cairn.perception.FrameOwner")?;
    // SAFETY: NumPy retains the capsule as its base. Its Bytes handle shares the
    // same immutable allocation as pixels and keeps that allocation at a stable
    // address. Python receives the array only after it has been marked read-only.
    let array = unsafe { PyArray3::borrow_from_array(&pixels, owner.into_any()) };
    array.try_readwrite()?.make_nonwriteable();
    Ok((array.unbind(), pixel_format))
}

#[gen_stub_pyclass]
#[pyclass(weakref, module = "cairn.perception", name = "PerceptionSample")]
pub(crate) struct PyPerceptionSample {
    result: Option<Py<PyPerceptionResult>>,
    frame: Option<Py<PyArray3<u8>>>,
    pixel_format: Option<String>,
}

impl PyPerceptionSample {
    pub(crate) fn new(
        py: Python<'_>,
        result: Option<PerceptionResult>,
        frame: Option<PerceptionFrame>,
    ) -> PyResult<Self> {
        let (frame, pixel_format) = frame
            .map(|frame| frame_to_numpy(py, frame))
            .transpose()?
            .unzip();
        Ok(Self {
            result: result
                .map(|result| Py::new(py, PyPerceptionResult::from_result(py, result)?))
                .transpose()?,
            frame,
            pixel_format,
        })
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyPerceptionSample {
    #[getter]
    fn result(&self, py: Python<'_>) -> Option<Py<PyPerceptionResult>> {
        self.result.as_ref().map(|result| result.clone_ref(py))
    }

    #[getter]
    fn frame(&self, py: Python<'_>) -> Option<Py<PyArray3<u8>>> {
        self.frame.as_ref().map(|frame| frame.clone_ref(py))
    }

    #[getter]
    fn pixel_format(&self) -> Option<&str> {
        self.pixel_format.as_deref()
    }
}
