use super::step_value::step_value;
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority};
use serde_json::{json, Value};

pub(crate) fn history_value(entry: &HistoryEntry) -> Value {
    json!({
        "at": entry.at,
        "actor": entry.actor,
        "event": event_value(&entry.event),
        "priority": match entry.priority {
            Priority::One => "one",
            Priority::Routine => "routine",
        },
        "evidence": entry.evidence,
    })
}

fn event_value(event: &HistoryEvent) -> Value {
    match event {
        HistoryEvent::Cut => json!("cut"),
        HistoryEvent::Step(step) => json!({ "step": step_value(step) }),
        HistoryEvent::FailedLanding { detail } => json!({ "failed_landing": { "detail": detail } }),
    }
}
