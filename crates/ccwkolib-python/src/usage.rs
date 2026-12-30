use pyo3::prelude::*;

use crate::usage_error::UsageError;

pub(crate) fn usage(py: Python<'_>, reason: &str) -> PyErr {
    let error = UsageError::new_err(reason.to_owned());
    match error.value(py).setattr("reason", reason) {
        Ok(()) => error,
        Err(failure) => failure,
    }
}
