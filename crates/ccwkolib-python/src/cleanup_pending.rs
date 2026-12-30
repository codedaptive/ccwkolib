use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use ccwkolib_core::ledger_cleanup_pending;
use pyo3::prelude::*;
use serde_json::{json, Value};

#[pyfunction(signature = (store))]
pub(crate) fn cleanup_pending(py: Python<'_>, store: String) -> PyResult<Py<PyAny>> {
    let pending = answer_value(py, ledger_cleanup_pending(&open_store(py, store)?), None)?;
    json_to_py(
        py,
        Value::Array(
            pending
                .iter()
                .map(|item| json!({"id": item.id, "group": item.group, "error": item.error}))
                .collect(),
        ),
    )
}
