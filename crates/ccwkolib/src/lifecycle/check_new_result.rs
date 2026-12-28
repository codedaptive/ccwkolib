use super::{check_id, evidence_missing, require_report, PromotionResult, Refusal, Report};

pub(crate) fn check_new_result(
    earlier: &[PromotionResult],
    result: &PromotionResult,
) -> Result<(), Refusal> {
    let required = [&result.id, &result.name, &result.revision, &result.scope];
    if required.iter().any(|text| text.trim().is_empty()) {
        return Err(evidence_missing(
            "the result has no id, name, revision or scope",
        ));
    }
    require_report(&Report {
        at: result.at.clone(),
        actor: result.actor.clone(),
        evidence: result.evidence.clone(),
    })?;
    check_id(&result.id)?;
    check_id(&result.name)?;
    if earlier.iter().any(|entry| entry.id == result.id) {
        return Err(Refusal {
            rule: "result-exists".into(),
            reason: format!("a result with the id {:?} exists", result.id),
        });
    }
    let Some(superseded) = &result.supersedes else {
        return Ok(());
    };
    if earlier.iter().any(|entry| {
        entry.id == *superseded && entry.name == result.name && entry.scope == result.scope
    }) {
        return Ok(());
    }
    Err(Refusal {
        rule: "supersedes-unknown".into(),
        reason: format!(
            "supersedes names {superseded:?}, which is not an earlier result with the same name and scope"
        ),
    })
}
