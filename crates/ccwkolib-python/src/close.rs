use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use crate::string_sequence::string_sequence;
use crate::usage::usage;
use ccwkolib_core::{ledger_apply, record_value, Removal, Report, Step};
use pyo3::prelude::*;

#[pyfunction(
    signature = (store, order, *, at, actor, removed=false, kept=None, clean_failed=None, evidence=Vec::new()),
    text_signature = "(store, order, *, at, actor, removed=False, kept=None, clean_failed=None, evidence=())"
)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn close(
    py: Python<'_>,
    store: String,
    order: String,
    at: String,
    actor: String,
    removed: bool,
    kept: Option<&Bound<'_, PyAny>>,
    clean_failed: Option<String>,
    #[pyo3(from_py_with = string_sequence)] evidence: Vec<String>,
) -> PyResult<Py<PyAny>> {
    let removal = match (removed, kept.map(string_sequence).transpose()?, clean_failed) {
        (true, None, None) => Removal::Removed,
        (false, Some(entries), None) if !entries.is_empty() => Removal::Kept(entries),
        (false, None, Some(error)) => Removal::Failed { error },
        _ => {
            return Err(usage(
                py,
                "close takes exactly one of --removed, --kept or --clean-failed",
            ))
        }
    };
    let record = answer_value(
        py,
        ledger_apply(
            &mut open_store(py, store)?,
            &order,
            Step::Close { removal },
            Report { at, actor, evidence },
        ),
        Some(&order),
    )?;
    json_to_py(py, record_value(&record))
}
