// SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0

use cairn::media;
use pyo3::exceptions::{PyLookupError, PyRuntimeError, PyTypeError};
use pyo3::prelude::{Bound, PyErr, PyResult};
use pyo3::types::{PyAnyMethods, PyDict, PyModule, PyModuleMethods, PyTuple};
use pyo3::{Py, PyAny, PyRef, Python, pyclass, pymethods};
use pyo3_async_runtimes::tokio as tokio_runtime;
use pyo3_stub_gen::derive::{gen_methods_from_python, gen_stub_pyclass, gen_stub_pymethods};
use pyo3_stub_gen::inventory::submit;

use crate::camera_types::add_stream_configuration_bindings;
use crate::device::{PyDevice, PyDeviceType};
use crate::device_types::{
    PyAudioFormat, PyDeviceStreamConfiguration, PyDeviceStreamFormat, PyDeviceStreamFormatFilter,
};

pub(crate) fn map_media_error(error: media::MediaError) -> PyErr {
    match error {
        media::MediaError::NotFound(_) => PyLookupError::new_err(error.to_string()),
        media::MediaError::Transport(message) => PyRuntimeError::new_err(message),
        media::MediaError::InvalidResponse(message) => PyRuntimeError::new_err(message),
    }
}

/// Client for the Cairn media service.
///
/// Connects over gRPC to discover media devices and their stream configurations.
#[gen_stub_pyclass(module = "cairn.media")]
#[pyclass(module = "cairn", name = "Media")]
pub struct PyMedia {
    inner: media::Media,
}

#[gen_stub_pymethods]
#[pymethods]
impl PyMedia {
    /// Discover configurations for a device. None means unfiltered discovery; video filters apply only to cameras.
    #[pyo3(signature = (device_id, filter=None))]
    fn get_device_stream_configurations(
        &self,
        py: Python<'_>,
        device_id: u64,
        filter: Option<PyRef<'_, PyDeviceStreamFormatFilter>>,
    ) -> PyResult<Vec<PyDeviceStreamConfiguration>> {
        let filter = filter.map(|filter| filter.to_rust(py));
        py.detach(|| {
            tokio_runtime::get_runtime().block_on(
                self.inner
                    .get_device_stream_configurations(device_id, filter),
            )
        })
        .map(|values| {
            values
                .into_iter()
                .map(PyDeviceStreamConfiguration)
                .collect()
        })
        .map_err(map_media_error)
    }

    /// List devices, optionally filtered by type. Discovery failures raise RuntimeError.
    #[pyo3(signature = (device_type=None))]
    fn list_devices(
        &self,
        py: Python<'_>,
        device_type: Option<PyDeviceType>,
    ) -> PyResult<Vec<PyDevice>> {
        let device_type = device_type.map(Into::into);
        py.detach(|| tokio_runtime::get_runtime().block_on(self.inner.list_devices(device_type)))
            .map(|devices| devices.into_iter().map(PyDevice::from).collect())
            .map_err(map_media_error)
    }

    /// Select a device by ID or type. Type selection returns None when no devices match.
    /// Supply exactly one of device_id or device_type; otherwise raises TypeError when awaited.
    /// A missing ID raises LookupError; discovery failures raise RuntimeError.
    #[pyo3(signature = (*, device_type=None, device_id=None))]
    #[gen_stub(skip)]
    fn get_device<'py>(
        &self,
        py: Python<'py>,
        device_type: Option<PyDeviceType>,
        device_id: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let device_type = device_type.map(Into::into);
        let client = self.inner.clone();
        tokio_runtime::future_into_py(py, async move {
            let selector = match (device_type, device_id) {
                (Some(device_type), None) => media::DeviceSelector::Type(device_type),
                (None, Some(id)) => media::DeviceSelector::Id(id),
                _ => {
                    return Err(PyTypeError::new_err(
                        "get_device() requires exactly one of device_type or device_id",
                    ));
                }
            };
            let device = client.get_device(selector).await.map_err(map_media_error)?;
            Ok(device.map(PyDevice::from))
        })
    }

    #[new]
    #[gen_stub(skip)]
    #[pyo3(signature = (*_args, **_kwargs))]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        Err(PyTypeError::new_err(
            "Media cannot be constructed directly. \
             Use 'await Media.connect(endpoint)' inside an async function.",
        ))
    }

    /// Connect to the media service without blocking the Python event loop.
    ///
    /// Call and await this method inside a running asyncio loop.
    /// ``None`` uses ``http://127.0.0.1:50051``. Initialization failures
    /// raise ``RuntimeError``; no client is returned until the service is ready.
    #[staticmethod]
    #[pyo3(signature = (endpoint=None))]
    #[gen_stub(override_return_type(
        type_repr = "collections.abc.Awaitable[Media]",
        imports = ("collections.abc",)
    ))]
    fn connect<'py>(py: Python<'py>, endpoint: Option<String>) -> PyResult<Bound<'py, PyAny>> {
        tokio_runtime::future_into_py(py, async move {
            let inner = media::Media::connect(endpoint)
                .await
                .map_err(map_media_error)?;
            Python::attach(|py| Py::new(py, Self { inner }))
        })
    }
}

submit! {
    gen_methods_from_python! {
        r#"
        import collections.abc
        from typing import overload

        class PyMedia:
            @overload
            def get_device(self, *, device_id: int) -> collections.abc.Awaitable[Device]:
                """Select by ID. Raises LookupError if absent, or RuntimeError if discovery fails."""

            @overload
            def get_device(self, *, device_type: DeviceType) -> collections.abc.Awaitable[Device | None]:
                """Select the first device of this type, or None. Discovery failures raise RuntimeError."""
        "#
    }
}

pub(crate) fn register(parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let module = PyModule::new(parent.py(), "cairn.media")?;
    add_stream_configuration_bindings(&module)?;
    module.add_class::<PyDeviceType>()?;
    module.add_class::<PyDevice>()?;
    module.add_class::<PyAudioFormat>()?;
    module.add_class::<PyDeviceStreamFormat>()?;
    module.add_class::<PyDeviceStreamFormatFilter>()?;
    module.add_class::<PyDeviceStreamConfiguration>()?;
    module.add_class::<PyMedia>()?;
    parent.add_submodule(&module)?;
    parent
        .py()
        .import("sys")?
        .getattr("modules")?
        .set_item("cairn.media", module)?;
    Ok(())
}

pyo3_stub_gen::module_doc!(
    "cairn.media",
    "Python interface for device discovery and their stream configurations."
);
