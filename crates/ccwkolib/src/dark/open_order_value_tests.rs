use super::ledger_read_tests::order;
use super::open_order_value;
use crate::lifecycle::{HistoryEntry, HistoryEvent, LastOutcomes, OpenOrder, Priority, State, Step, TestOutcome};
use serde_json::json;

fn entry(event: HistoryEvent, priority: Priority) -> HistoryEntry {
    HistoryEntry { at: "2026-12-25T10:00:00Z".into(), actor: "coord".into(), event, priority, evidence: vec!["log".into()] }
}

#[test]
fn open_order_value_has_the_published_shape() {
    let record = json!({
        "id": "wo-1", "group": "lib", "parent": null, "attempt_of": null, "goal": "goal", "done_when": "done",
        "declared_paths": [], "needs": [], "partners": [], "folder": null, "state": "pushed",
        "history": [], "evidence": [], "results": []
    });
    let none = LastOutcomes { join: None, zone_test: None, push: None, failed_landing: None };
    let all = LastOutcomes {
        join: Some(entry(HistoryEvent::Step(Step::Join { revision: "r1".into(), set: None }), Priority::Routine)),
        zone_test: Some(entry(HistoryEvent::Step(Step::ZoneTestPass {
            revision: "r2".into(), outcome: TestOutcome::Passed }), Priority::Routine)),
        push: Some(entry(HistoryEvent::Step(Step::PushVerified {
            pushed: "r3".into(), remote: "r4".into() }), Priority::Routine)),
        failed_landing: Some(entry(HistoryEvent::FailedLanding { detail: "conflict".into() }, Priority::One)),
    };
    for (label, last_outcomes, gaps, expected_outcomes, expected_gaps) in [
        ("nothing yet", none, vec![],
            json!({"join": null, "zone_test": null, "push": null, "failed_landing": null}), json!([])),
        ("every outcome", all, vec!["docs".to_string(), "tests".to_string()], json!({
            "join": {"at": "2026-12-25T10:00:00Z", "actor": "coord", "priority": "routine", "evidence": ["log"],
                "event": {"step": {"join": {"revision": "r1", "set": null}}}},
            "zone_test": {"at": "2026-12-25T10:00:00Z", "actor": "coord", "priority": "routine", "evidence": ["log"],
                "event": {"step": {"zone_test_pass": {"revision": "r2", "outcome": "passed"}}}},
            "push": {"at": "2026-12-25T10:00:00Z", "actor": "coord", "priority": "routine", "evidence": ["log"],
                "event": {"step": {"push_verified": {"pushed": "r3", "remote": "r4"}}}},
            "failed_landing": {"at": "2026-12-25T10:00:00Z", "actor": "coord", "priority": "one", "evidence": ["log"],
                "event": {"failed_landing": {"detail": "conflict"}}}
        }), json!(["docs", "tests"])),
    ] {
        let open = OpenOrder { order: order("wo-1", State::Pushed), last_outcomes, gaps };
        let expected = json!({"record": record, "last_outcomes": expected_outcomes, "gaps": expected_gaps});
        assert_eq!(open_order_value(&open), expected, "{label}");
    }
}
