use std::collections::BTreeMap;

use super::{AlternativeStatus, AlternativeVerdict};
use crate::lifecycle::{PromotionResult, ResultOutcome};

pub(crate) fn judge_name(
    name: &str,
    reporters: &BTreeMap<String, Vec<String>>,
    revision: &str,
    scope: &str,
    results: &[PromotionResult],
) -> AlternativeVerdict {
    let allowed = reporters.get(name);
    let counting: Vec<&PromotionResult> = results
        .iter()
        .filter(|result| result.name == name && result.scope == scope)
        .filter(|result| allowed.is_none_or(|actors| actors.contains(&result.actor)))
        .collect();
    let superseded = |result: &PromotionResult| {
        counting
            .iter()
            .any(|other| other.supersedes.as_ref() == Some(&result.id))
    };
    let deciding = counting
        .iter()
        .rev()
        .filter(|result| result.revision == revision && !superseded(result))
        .max_by_key(|result| (result.at.as_str(), outcome_rank(result.outcome)));
    AlternativeVerdict {
        name: name.to_string(),
        revision: revision.to_string(),
        status: match deciding.map(|result| result.outcome) {
            Some(ResultOutcome::Pass) => AlternativeStatus::Pass,
            Some(ResultOutcome::Fail) => AlternativeStatus::Fail,
            Some(ResultOutcome::Held) => AlternativeStatus::Held,
            None if counting.is_empty() => AlternativeStatus::Missing,
            None => AlternativeStatus::Stale,
        },
        result: deciding.map(|result| result.id.clone()),
    }
}

fn outcome_rank(outcome: ResultOutcome) -> u8 {
    match outcome {
        ResultOutcome::Pass => 0,
        ResultOutcome::Held => 1,
        ResultOutcome::Fail => 2,
    }
}
