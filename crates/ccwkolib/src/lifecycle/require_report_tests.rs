use super::{require_report, Report};

#[test]
fn time_in_fixed_form_accepted() {
    for (label, at) in [
        ("ordinary", "2026-12-25T00:00:00Z"),
        ("lower bounds", "0000-01-01T00:00:00Z"),
        ("upper bounds", "2026-12-31T23:59:59Z"),
        ("no calendar check", "2026-02-30T12:00:00Z"),
    ] {
        let report = Report { at: at.into(), actor: "actor".into(), evidence: vec![] };
        assert_eq!(require_report(&report), Ok(()), "{label}");
    }
}

#[test]
fn fractional_or_offset_time_refused() {
    assert_eq!("2026-12-25T00:00:0é".len(), 20);
    let mut failures = Vec::new();
    for (label, at) in [
        ("fractional", "2026-12-25T00:00:00.000Z"),
        ("offset", "2026-12-25T00:00:00+00:00"),
        ("missing Z", "2026-12-25T00:00:00"),
        ("lowercase t", "2026-12-25t00:00:00Z"),
        ("lowercase z", "2026-12-25T00:00:00z"),
        ("date only", "2026-12-25"),
        ("month 00", "2026-00-25T00:00:00Z"),
        ("month 13", "2026-13-25T00:00:00Z"),
        ("day 00", "2026-12-00T00:00:00Z"),
        ("day 32", "2026-12-32T00:00:00Z"),
        ("hour 24", "2026-12-25T24:00:00Z"),
        ("minute 60", "2026-12-25T00:60:00Z"),
        ("second 60", "2026-12-25T00:00:60Z"),
        ("leading space", " 2026-12-25T00:00:00Z"),
        ("trailing space", "2026-12-25T00:00:00Z "),
        ("multibyte", "2026-12-25T00:00:0é"),
    ] {
        let report = Report { at: at.into(), actor: "actor".into(), evidence: vec![] };
        match std::panic::catch_unwind(|| require_report(&report)) {
            Ok(Err(refusal)) if refusal.rule == "bad-time" => (),
            outcome => failures.push((label, format!("{outcome:?}"))),
        }
    }
    assert!(failures.is_empty(), "bad-time rows failed: {failures:?}");
}

#[test]
fn blank_time_is_evidence_missing() {
    for (label, at, actor) in [
        ("blank time", "", "actor"),
        ("blank actor", "2026-12-25T00:00:00Z", ""),
        ("whitespace time", "  \t", "actor"),
        ("whitespace actor", "2026-12-25T00:00:00Z", "  \t"),
        ("both blank", "", ""),
    ] {
        let report = Report { at: at.into(), actor: actor.into(), evidence: vec![] };
        let refusal = require_report(&report).expect_err(label);
        assert_eq!(refusal.rule, "evidence-missing", "{label}");
        assert_eq!(refusal.reason, "the report has no time or no actor", "{label}");
    }
}
