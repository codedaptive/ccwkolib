use ccwkolib::{HistoryEntry, HistoryEvent, Priority, State, WorkOrder};
use serde_json::Value;
use super::{scope_record, step, text};

pub fn lifecycle_record(value: &Value) -> WorkOrder {
    let mut order = scope_record(value);
    if let Some(goal) = value["goal"].as_str() { order.goal = goal.into(); }
    if let Some(done) = value["done_when"].as_str() { order.done_when = done.into(); }
    order.state = match value["state"].as_str().unwrap() {
        "cut" => State::Cut, "joined" => State::Joined, "zone_tested" => State::ZoneTested,
        "pushed" => State::Pushed, "closed" => State::Closed, "withdrawn" => State::Withdrawn,
        other => panic!("unknown state: {other}"),
    };
    if let Some(history) = value["history"].as_array() {
        order.history = history.iter().map(|entry| {
            let transition = entry["transition"].as_str().unwrap();
            HistoryEntry { at: text(&entry["time"]), actor: text(&entry["actor"]),
                event: if transition == "cut" { HistoryEvent::Cut } else { HistoryEvent::Step(step(transition, &entry["evidence"])) },
                priority: Priority::Routine, evidence: vec![] }
        }).collect();
    }
    order
}
