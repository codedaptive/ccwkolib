use super::{require_report, Report};

#[test]
fn require_report_refuses_blank_time_or_actor() {
    for (label, at, actor, expected) in [
        ("blank time", "", "actor", Some(("evidence-missing", "the report has no time or no actor"))),
        ("blank actor", "2026-12-25T00:00:00Z", "", Some(("evidence-missing", "the report has no time or no actor"))),
        ("whitespace time", "  \t", "actor", Some(("evidence-missing", "the report has no time or no actor"))),
        ("whitespace actor", "2026-12-25T00:00:00Z", "  \t", Some(("evidence-missing", "the report has no time or no actor"))),
        ("both blank", "", "", Some(("evidence-missing", "the report has no time or no actor"))),
        ("filled", "2026-12-25T00:00:00Z", "actor", None),
    ] {
        let report = Report { at: at.into(), actor: actor.into(), evidence: vec![] };
        match expected {
            Some((rule, reason)) => {
                let refusal = require_report(&report).expect_err(label);
                assert_eq!(refusal.rule, rule, "{label}");
                assert_eq!(refusal.reason, reason, "{label}");
            }
            None => assert_eq!(require_report(&report), Ok(()), "{label}"),
        }
    }
}
