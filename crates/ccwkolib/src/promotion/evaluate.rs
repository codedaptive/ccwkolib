use std::collections::BTreeMap;

use super::{
    judge_name, AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict,
    Revisions,
};
use crate::lifecycle::PromotionResult;

pub fn evaluate(
    requirements: &[String],
    reporters: &BTreeMap<String, Vec<String>>,
    revisions: &Revisions,
    scope: &str,
    results: &[PromotionResult],
) -> Evaluation {
    let judge = |name: &str| {
        let revision = revisions.by_name.get(name).unwrap_or(&revisions.default);
        judge_name(name, reporters, revision, scope, results)
    };
    let verdicts: Vec<ItemVerdict> = requirements
        .iter()
        .map(|item| {
            let alternatives: Vec<AlternativeVerdict> = item.split('|').map(judge).collect();
            ItemVerdict {
                requirement: item.clone(),
                status: status_of(&alternatives),
                alternatives,
            }
        })
        .collect();
    let items_with = |status: ItemStatus| -> Vec<String> {
        verdicts
            .iter()
            .filter(|verdict| verdict.status == status)
            .map(|verdict| verdict.requirement.clone())
            .collect()
    };
    Evaluation {
        eligible: verdicts
            .iter()
            .all(|verdict| verdict.status == ItemStatus::Satisfied),
        missing: items_with(ItemStatus::Missing),
        failed: items_with(ItemStatus::Failed),
        held: items_with(ItemStatus::Held),
        stale: items_with(ItemStatus::Stale),
        requirements: verdicts,
    }
}

fn status_of(alternatives: &[AlternativeVerdict]) -> ItemStatus {
    [
        (AlternativeStatus::Pass, ItemStatus::Satisfied),
        (AlternativeStatus::Fail, ItemStatus::Failed),
        (AlternativeStatus::Held, ItemStatus::Held),
        (AlternativeStatus::Stale, ItemStatus::Stale),
    ]
    .into_iter()
    .find(|(status, _)| alternatives.iter().any(|entry| entry.status == *status))
    .map_or(ItemStatus::Missing, |(_, item)| item)
}
