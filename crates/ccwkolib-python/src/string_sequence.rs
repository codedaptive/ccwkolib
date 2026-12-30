use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyByteArray, PyBytes, PySequence, PyString};

pub(crate) fn string_sequence(value: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    if value.is_instance_of::<PyString>()
        || value.is_instance_of::<PyBytes>()
        || value.is_instance_of::<PyByteArray>()
    {
        return Err(PyTypeError::new_err(
            "expected an ordered sequence of strings",
        ));
    }
    value
        .cast::<PySequence>()?
        .try_iter()?
        .map(|member| member.and_then(|item| item.extract::<String>()))
        .collect()
}
