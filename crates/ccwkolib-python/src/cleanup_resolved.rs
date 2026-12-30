use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use crate::string_sequence::string_sequence;
use ccwkolib_core::{ledger_cleanup_resolved, record_value, Report};
use pyo3::prelude::*;

#[pyfunction(
    signature = (store, order, *, at, actor, evidence=Vec::new()),
    text_signature = "(store, order, *, at, actor, evidence=())"
)]
pub(crate) fn cleanup_resolved(
    py: Python<'_>,
    store: String,
    order: String,
    at: String,
    actor: String,
    #[pyo3(from_py_with = string_sequence)] evidence: Vec<String>,
) -> PyResult<Py<PyAny>> {
    let record = answer_value(
        py,
        ledger_cleanup_resolved(
            &mut open_store(py, store)?,
            &order,
            Report { at, actor, evidence },
        ),
        Some(&order),
    )?;
    json_to_py(py, record_value(&record))
}
