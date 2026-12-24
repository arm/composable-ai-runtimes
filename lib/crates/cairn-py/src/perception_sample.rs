// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use numpy::PyArray3;
use pyo3::{Py, Python, pyclass, pymethods};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

use crate::perception_result::PyPerceptionResult;

use {
    crate::perception::{PerceptionError, perception_error},
    bytes::Bytes,
    cairn::perception::{PerceptionFrame, PerceptionSession, result::PerceptionResult},
    numpy::{PyArrayMethods, get_array_module, ndarray::ArrayView3},
    pyo3::{
        Bound, PyAny, PyRefMut, PyResult,
        exceptions::{PyRuntimeError, PyValueError},
        types::{PyCapsule, PyWeakrefMethods, PyWeakrefReference},
    },
    pyo3_async_runtimes::tokio as tokio_runtime,
    std::time::Duration,
};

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

/// One sample acquired on entry to a ``ResultRequest`` context.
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
        include_frame: bool,
    ) -> PyResult<Self> {
        let frame = match (include_frame, frame) {
            (true, None) => {
                return Err(PerceptionError::new_err(
                    "invalid perception response: requested frame is missing",
                ));
            }
            (true, frame) => frame,
            (false, _) => None,
        };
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

    pub(crate) fn release_frame_view(&mut self) {
        self.frame = None;
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyPerceptionSample {
    /// One decoded ``PerceptionResult``, which can contain multiple entries.
    /// Returns ``None`` if the service omitted the result packet.
    #[getter]
    fn result(&self, py: Python<'_>) -> Option<Py<PyPerceptionResult>> {
        self.result.as_ref().map(|result| result.clone_ref(py))
    }

    /// Read-only NumPy ``uint8`` array with shape ``(height, width, channels)``,
    /// or ``None`` if no frame was requested.
    /// Exiting the ``async with`` block sets ``sample.frame`` to ``None``, even on error.
    /// A retained array or slice stays valid and holds the transport buffer,
    /// which can prevent delivery of new frames. To release the buffer and keep
    /// a writable image, save only ``sample.frame.copy()`` inside the block.
    #[gen_stub(override_return_type(type_repr = "_frame._Frame_co", imports = ("cairn.perception._frame",)))]
    #[getter]
    fn frame(&self, py: Python<'_>) -> Option<Py<PyArray3<u8>>> {
        self.frame.as_ref().map(|frame| frame.clone_ref(py))
    }

    /// Pixel format of the original frame (BGRA, RGBA, RGB, BGR, or GRAY),
    /// or ``None`` if no frame was requested. Remains available after exit.
    #[gen_stub(override_return_type(type_repr = "_frame._Format_co", imports = ("cairn.perception._frame",)))]
    #[getter]
    fn pixel_format(&self) -> Option<&str> {
        self.pixel_format.as_deref()
    }
}

struct PendingRequest {
    session: PerceptionSession,
    include_frame: bool,
    timeout: Duration,
}

/// Single-use async context manager that yields one ``PerceptionSample``.
/// Use ``async with session.get_result() as sample:`` to request a frame
/// alongside the results, or pass ``include_frame=False`` for results alone.
/// Acquisition and the timeout (2.0 seconds by default) start on context entry.
#[gen_stub_pyclass]
#[pyclass(module = "cairn.perception", name = "ResultRequest")]
pub(crate) struct PyResultRequest {
    pending: Option<PendingRequest>,
    // A canceled acquisition must not leave its undelivered sample owned by this context.
    sample: Option<Py<PyWeakrefReference>>,
}

impl PyResultRequest {
    pub(crate) fn new(session: PerceptionSession, include_frame: bool, timeout: Duration) -> Self {
        Self {
            pending: Some(PendingRequest {
                session,
                include_frame,
                timeout,
            }),
            sample: None,
        }
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyResultRequest {
    /// Acquire one sample. Reusing this request raises ``RuntimeError``.
    #[gen_stub(override_return_type(type_repr = "collections.abc.Awaitable[PerceptionSample[_frame._Frame_co, _frame._Format_co]]", imports = ("collections.abc", "cairn.perception._frame")))]
    fn __aenter__<'py>(
        mut slf: PyRefMut<'_, Self>,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let pending = slf
            .pending
            .take()
            .ok_or_else(|| PyRuntimeError::new_err("result request is single-use"))?;
        let request: Py<Self> = slf.into();
        tokio_runtime::future_into_py(py, async move {
            let response = pending
                .session
                .get_result(pending.include_frame, pending.timeout)
                .await
                .map_err(perception_error)?;
            Python::attach(|py| {
                let sample = Py::new(
                    py,
                    PyPerceptionSample::new(
                        py,
                        response.results,
                        response.frame,
                        pending.include_frame,
                    )?,
                )?;
                let weak = PyWeakrefReference::new(sample.bind(py).as_any())?.unbind();
                request.try_borrow_mut(py)?.sample = Some(weak);
                Ok(sample)
            })
        })
    }

    /// Clear ``sample.frame`` and propagate any exception from the ``async with`` block.
    #[gen_stub(override_return_type(type_repr = "collections.abc.Awaitable[bool]", imports = ("collections.abc",)))]
    fn __aexit__<'py>(
        &mut self,
        py: Python<'py>,
        _exception_type: Py<PyAny>,
        _exception: Py<PyAny>,
        _traceback: Py<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if let Some(weak) = self.sample.take()
            && let Some(sample) = weak.bind(py).upgrade_as::<PyPerceptionSample>()?
        {
            sample.try_borrow_mut()?.release_frame_view();
        }
        tokio_runtime::future_into_py(py, async { Ok(false) })
    }
}

pub(crate) fn timeout_duration(seconds: f64) -> PyResult<Duration> {
    match Duration::try_from_secs_f64(seconds) {
        Ok(duration) if !duration.is_zero() => Ok(duration),
        _ => Err(PyValueError::new_err(
            "timeout must be finite, positive, and representable as a nonzero duration",
        )),
    }
}
