use super::record_value::record_value;
use crate::lifecycle::{
    HistoryEntry, HistoryEvent, Partner, Priority, Removal, State, Step, TestOutcome, WorkOrder,
};
use crate::scope::NeedEntry;
use serde_json::json;

#[test]
fn record_value_has_the_published_shape() {
    let close = |removal| HistoryEvent::Step(Step::Close { removal });
    let rows = [
        (State::Cut, "cut", HistoryEvent::Cut, json!("cut")),
        (
            State::Joined,
            "joined",
            HistoryEvent::Step(Step::Join { revision: "r1".into(), set: None }),
            json!({"step": {"join": {"revision": "r1", "set": null}}}),
        ),
        (
            State::Joined,
            "joined",
            HistoryEvent::Step(Step::Join { revision: "r1".into(), set: Some("pair".into()) }),
            json!({"step": {"join": {"revision": "r1", "set": "pair"}}}),
        ),
        (
            State::ZoneTested,
            "zone_tested",
            HistoryEvent::Step(Step::ZoneTestPass {
                revision: "r1".into(),
                outcome: TestOutcome::Passed,
            }),
            json!({"step": {"zone_test_pass": {"revision": "r1", "outcome": "passed"}}}),
        ),
        (
            State::Joined,
            "joined",
            HistoryEvent::Step(Step::ZoneTestPass {
                revision: "r1".into(),
                outcome: TestOutcome::Failed,
            }),
            json!({"step": {"zone_test_pass": {"revision": "r1", "outcome": "failed"}}}),
        ),
        (
            State::Pushed,
            "pushed",
            HistoryEvent::Step(Step::PushVerified { pushed: "r1".into(), remote: "r2".into() }),
            json!({"step": {"push_verified": {"pushed": "r1", "remote": "r2"}}}),
        ),
        (
            State::Closed,
            "closed",
            close(Removal::Removed),
            json!({"step": {"close": {"removal": "removed"}}}),
        ),
        (
            State::Closed,
            "closed",
            close(Removal::Kept(vec!["a".into()])),
            json!({"step": {"close": {"removal": {"kept": ["a"]}}}}),
        ),
        (
            State::Closed,
            "closed",
            close(Removal::Failed { error: "busy".into() }),
            json!({"step": {"close": {"removal": {"failed": {"error": "busy"}}}}}),
        ),
        (
            State::Withdrawn,
            "withdrawn",
            HistoryEvent::Step(Step::Withdraw { reason: "moot".into() }),
            json!({"step": {"withdraw": {"reason": "moot"}}}),
        ),
    ];
    for (state, state_name, event, event_json) in rows {
        let order = WorkOrder {
            id: "wo-1".into(),
            group: "lib".into(),
            parent: Some("wo-0".into()),
            attempt_of: None,
            goal: "g".into(),
            done_when: "d".into(),
            declared_paths: vec!["src".into()],
            needs: vec![NeedEntry { at: "t0".into(), path: "docs".into(), actor: "lead".into() }],
            partners: vec![Partner {
                group: "wuji".into(),
                work_order: None,
                observed_revision: "abc".into(),
            }],
            folder: None,
            state,
            history: vec![HistoryEntry {
                at: "t1".into(),
                actor: "coord".into(),
                event,
                priority: Priority::Routine,
                evidence: vec!["log".into()],
            }],
            evidence: vec!["receipt".into()],
        };
        let expected = json!({
            "id": "wo-1",
            "group": "lib",
            "parent": "wo-0",
            "attempt_of": null,
            "goal": "g",
            "done_when": "d",
            "declared_paths": ["src"],
            "needs": [{"at": "t0", "path": "docs", "actor": "lead"}],
            "partners": [{"group": "wuji", "work_order": null, "observed_revision": "abc"}],
            "folder": null,
            "state": state_name,
            "history": [{
                "at": "t1",
                "actor": "coord",
                "event": event_json,
                "priority": "routine",
                "evidence": ["log"]
            }],
            "evidence": ["receipt"]
        });
        assert_eq!(record_value(&order), expected);
    }
}
