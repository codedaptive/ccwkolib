use ccwkolib::{HistoryEntry, HistoryEvent, Removal, State, Step, WorkOrder};
use serde_json::{json, Value};

fn history_json(entry: &HistoryEntry) -> Value {
    let (transition, evidence) = match &entry.event {
        HistoryEvent::Cut => ("cut", json!({})),
        HistoryEvent::Step(Step::Join { revision, .. }) => ("join", json!({"joined_revision": revision})),
        HistoryEvent::Step(Step::ZoneTestPass { revision, .. }) => ("zone_test_pass", json!({"tested_revision": revision})),
        HistoryEvent::Step(Step::PushVerified { pushed, remote }) => ("push_verified", json!({"pushed_revision": pushed, "remote_revision": remote})),
        HistoryEvent::Step(Step::Close { removal: Removal::Removed }) => ("close", json!({"folder_removal": {"outcome": "removed"}})),
        HistoryEvent::Step(Step::Close { removal: Removal::Kept(entries) }) => ("close", json!({"folder_removal": {"outcome": "kept", "entries": entries}})),
        other => panic!("unexpected history event {other:?}"),
    };
    json!({"transition": transition, "time": entry.at, "actor": entry.actor, "evidence": evidence})
}
pub fn lifecycle_json(order: &WorkOrder) -> Value {
    let state = match order.state {
        State::Cut => "cut", State::Joined => "joined", State::ZoneTested => "zone_tested",
        State::Pushed => "pushed", State::Closed => "closed", State::Withdrawn => "withdrawn",
    };
    json!({"id": order.id, "group": order.group, "goal": order.goal, "done_when": order.done_when,
        "folder": order.folder, "state": state, "history": order.history.iter().map(history_json).collect::<Vec<_>>()})
}
