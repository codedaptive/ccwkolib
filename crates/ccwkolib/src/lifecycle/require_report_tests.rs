use super::{require_report, Report};

#[test]
fn time_in_fixed_form_accepted() {
    for (label, at) in [
        ("ordinary", "2026-12-25T00:00:00Z"),
        ("lower bounds", "0000-01-01T00:00:00Z"),
        ("upper bounds", "2026-12-31T23:59:59Z"),
    ] {
        let report = Report { at: at.into(), actor: "actor".into(), evidence: vec![] };
        assert_eq!(require_report(&report), Ok(()), "{label}");
    }
}

#[test]
fn impossible_date_refused() {
    let mut failures = Vec::new();
    for (label, at, reason) in [
        ("february 30", "2026-02-30T12:00:00Z", "the time \"2026-02-30T12:00:00Z\" names a date that does not exist"),
        ("april 31", "2026-04-31T00:00:00Z", "the time \"2026-04-31T00:00:00Z\" names a date that does not exist"),
    ] {
        let report = Report { at: at.into(), actor: "actor".into(), evidence: vec![] };
        match require_report(&report) {
            Err(refusal) if refusal.rule == "bad-time" && refusal.reason == reason => (),
            outcome => failures.push((label, format!("{outcome:?}"))),
        }
    }
    assert!(failures.is_empty(), "impossible dates not refused: {failures:?}");
}

#[test]
fn leap_day_only_in_leap_year() {
    let mut failures = Vec::new();
    for (label, at, accepted) in [
        ("leap year", "2028-02-29T00:00:00Z", true),
        ("divisible by 400", "2000-02-29T00:00:00Z", true),
        ("year zero", "0000-02-29T00:00:00Z", true),
        ("non-leap year", "2026-02-29T00:00:00Z", false),
        ("century not divisible by 400", "1900-02-29T00:00:00Z", false),
    ] {
        let report = Report { at: at.into(), actor: "actor".into(), evidence: vec![] };
        let outcome = require_report(&report);
        let right = match &outcome {
            Ok(()) => accepted,
            Err(refusal) => !accepted && refusal.rule == "bad-time",
        };
        if !right {
            failures.push((label, format!("{outcome:?}")));
        }
    }
    assert!(failures.is_empty(), "leap day rows wrong: {failures:?}");
}

#[test]
fn fractional_or_offset_time_refused() {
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
        match require_report(&report) {
            Err(refusal) if refusal.rule == "bad-time" => (),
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
