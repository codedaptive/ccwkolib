use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use crate::usage::usage;
use ccwkolib_core::{
    evaluate_policy, evaluation_value, ledger_evaluate, Answer, EvaluationRequest, Revisions,
};
use pyo3::prelude::*;
use std::collections::BTreeMap;

#[pyfunction(signature = (
    *, transition, parent, scope, revision, policy_json,
    revision_of=None, results_json=None, order=None, store=None
))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn evaluate(
    py: Python<'_>,
    transition: String,
    parent: String,
    scope: String,
    revision: String,
    policy_json: String,
    revision_of: Option<BTreeMap<String, String>>,
    results_json: Option<String>,
    order: Option<String>,
    store: Option<String>,
) -> PyResult<Py<PyAny>> {
    let request = EvaluationRequest {
        transition,
        parent,
        scope,
        revisions: Revisions {
            default: revision,
            by_name: revision_of.unwrap_or_default(),
        },
        policy: policy_json,
        results: results_json,
    };
    let (state, evaluation) = match (order, store) {
        (None, None) => {
            let answer = evaluate_policy(&request, &[]).map_or_else(Answer::Refused, Answer::Done);
            (None, answer_value(py, answer, None)?)
        }
        (Some(id), Some(store)) => {
            let ledger = open_store(py, store)?;
            let (state, evaluation) =
                answer_value(py, ledger_evaluate(&ledger, &id, &request), Some(&id))?;
            (Some(state), evaluation)
        }
        _ => return Err(usage(py, "order and store must be supplied together")),
    };
    json_to_py(py, evaluation_value(&request, state, &evaluation))
}
