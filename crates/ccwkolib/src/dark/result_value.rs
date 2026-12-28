use crate::lifecycle::{PromotionResult, ResultOutcome};
use serde_json::{json, Value};

pub(crate) fn result_value(result: &PromotionResult) -> Value {
    let mut value = json!({
        "id": result.id,
        "name": result.name,
        "outcome": outcome_name(result.outcome),
        "revision": result.revision,
        "scope": result.scope,
        "at": result.at,
        "actor": result.actor,
        "evidence": result.evidence,
    });
    if let Some(superseded) = &result.supersedes {
        value["supersedes"] = json!(superseded);
    }
    value
}

fn outcome_name(outcome: ResultOutcome) -> &'static str {
    match outcome {
        ResultOutcome::Pass => "pass",
        ResultOutcome::Fail => "fail",
        ResultOutcome::Held => "held",
    }
}
