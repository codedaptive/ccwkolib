use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use crate::string_sequence::string_sequence;
use ccwkolib_core::{ledger_result, parse_result_outcome, record_value, Answer, PromotionResult};
use pyo3::prelude::*;

#[pyfunction(
    signature = (store, order, *, result_id, name, outcome, revision, scope, at, actor, evidence=Vec::new(), supersedes=None),
    text_signature = "(store, order, *, result_id, name, outcome, revision, scope, at, actor, evidence=(), supersedes=None)"
)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn record_result(
    py: Python<'_>,
    store: String,
    order: String,
    result_id: String,
    name: String,
    outcome: String,
    revision: String,
    scope: String,
    at: String,
    actor: String,
    #[pyo3(from_py_with = string_sequence)] evidence: Vec<String>,
    supersedes: Option<String>,
) -> PyResult<Py<PyAny>> {
    let mut ledger = open_store(py, store)?;
    let result = PromotionResult {
        id: result_id,
        name,
        outcome: answer_value(
            py,
            parse_result_outcome(&outcome).map_or_else(Answer::Refused, Answer::Done),
            Some(&order),
        )?,
        revision,
        scope,
        at,
        actor,
        evidence,
        supersedes,
    };
    let record = answer_value(py, ledger_result(&mut ledger, &order, result), Some(&order))?;
    json_to_py(py, record_value(&record))
}
