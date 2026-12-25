use super::{evidence_missing, Refusal};

#[test]
fn evidence_missing_names_the_rule_and_reason() {
    assert_eq!(evidence_missing("missing proof"), Refusal {
        rule: "evidence-missing".into(),
        reason: "missing proof".into(),
    });
}
