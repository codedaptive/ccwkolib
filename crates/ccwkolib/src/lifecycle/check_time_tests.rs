use crate::lifecycle::check_time;

#[test]
fn set_time_checked_without_actor() {
    for (at, expected) in [
        ("2026-12-25T00:00:00Z", None),
        ("", Some(("evidence-missing", "the time is blank"))),
        ("  ", Some(("evidence-missing", "the time is blank"))),
        ("2026-12-25T00:00:00.000Z", Some(("bad-time", "the time \"2026-12-25T00:00:00.000Z\" is not in the form YYYY-MM-DDTHH:MM:SSZ"))),
    ] {
        match expected {
            None => assert_eq!(check_time(at), Ok(()), "{at:?}"),
            Some((rule, reason)) => { let refusal = check_time(at).unwrap_err(); assert_eq!(refusal.rule, rule, "{at:?}"); assert_eq!(refusal.reason, reason, "{at:?}"); }
        }
    }
}
