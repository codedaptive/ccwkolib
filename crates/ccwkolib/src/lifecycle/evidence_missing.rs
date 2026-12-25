use super::Refusal;

pub(crate) fn evidence_missing(reason: impl Into<String>) -> Refusal {
    Refusal {
        rule: "evidence-missing".to_string(),
        reason: reason.into(),
    }
}
