use super::state_name::state_name;
use super::EvaluationRequest;
use crate::lifecycle::State;
use crate::promotion::{AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict};
use serde_json::{json, Value};

pub fn evaluation_value(
    request: &EvaluationRequest,
    state: Option<State>,
    evaluation: &Evaluation,
) -> Value {
    let mut value = json!({
        "eligible": evaluation.eligible,
        "transition": request.transition,
        "parent": request.parent,
        "scope": request.scope,
        "requirements": evaluation.requirements.iter().map(item_value).collect::<Vec<_>>(),
        "missing": evaluation.missing,
        "failed": evaluation.failed,
        "held": evaluation.held,
        "stale": evaluation.stale,
    });
    if let Some(state) = state {
        value["state"] = json!(state_name(state));
    }
    value
}

fn item_value(item: &ItemVerdict) -> Value {
    let status = match item.status {
        ItemStatus::Satisfied => "satisfied",
        ItemStatus::Failed => "failed",
        ItemStatus::Held => "held",
        ItemStatus::Stale => "stale",
        ItemStatus::Missing => "missing",
    };
    json!({
        "requirement": item.requirement,
        "status": status,
        "alternatives": item.alternatives.iter().map(alternative_value).collect::<Vec<_>>(),
    })
}

fn alternative_value(alternative: &AlternativeVerdict) -> Value {
    let status = match alternative.status {
        AlternativeStatus::Pass => "pass",
        AlternativeStatus::Fail => "fail",
        AlternativeStatus::Held => "held",
        AlternativeStatus::Stale => "stale",
        AlternativeStatus::Missing => "missing",
    };
    json!({
        "name": alternative.name,
        "revision": alternative.revision,
        "status": status,
        "result": alternative.result,
    })
}
