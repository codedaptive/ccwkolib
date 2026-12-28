use super::{parse_result_outcome, ResultOutcome};

#[test]
fn result_bad_outcome_refused() {
    for (text, expected) in [
        ("pass", Ok(ResultOutcome::Pass)),
        ("fail", Ok(ResultOutcome::Fail)),
        ("held", Ok(ResultOutcome::Held)),
        ("passed", Err("bad-outcome")),
        ("PASS", Err("bad-outcome")),
        ("", Err("bad-outcome")),
        ("maybe", Err("bad-outcome")),
    ] {
        let outcome = parse_result_outcome(text);
        assert_eq!(outcome.as_ref().map_err(|refusal| refusal.rule.as_str()), expected.as_ref().map_err(|rule| *rule), "{text:?}");
        if let Err(refusal) = outcome {
            assert!(refusal.reason.contains(&format!("{text:?}")), "{text:?}: {}", refusal.reason);
        }
    }
}
