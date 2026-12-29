use super::exact_fields::exact_fields;
use super::step_from_value::step_from_value;
use super::tagged_value::tagged_value;
use super::text_from_value::text_from_value;
use super::texts_from_value::texts_from_value;
use crate::lifecycle::{HistoryEntry, HistoryEvent, Priority};
use serde_json::Value;

pub(crate) fn history_from_value(value: &Value) -> Result<HistoryEntry, String> {
    let [at, actor, event, priority, evidence] = exact_fields(
        value,
        "history entry",
        ["at", "actor", "event", "priority", "evidence"],
    )?;
    Ok(HistoryEntry {
        at: text_from_value(at, "at")?,
        actor: text_from_value(actor, "actor")?,
        event: event_from_value(event)?,
        priority: priority_from_value(priority)?,
        evidence: texts_from_value(evidence, "evidence")?,
    })
}

fn event_from_value(value: &Value) -> Result<HistoryEvent, String> {
    if value == "cut" {
        return Ok(HistoryEvent::Cut);
    }
    if value == "cleanup_resolved" {
        return Ok(HistoryEvent::CleanupResolved);
    }
    match tagged_value(value, "event")? {
        ("dependency_added", producer) => Ok(HistoryEvent::DependencyAdded(text_from_value(
            producer, "dependency_added",
        )?)),
        ("step", step) => Ok(HistoryEvent::Step(step_from_value(step)?)),
        ("failed_landing", body) => {
            let [detail] = exact_fields(body, "failed_landing", ["detail"])?;
            Ok(HistoryEvent::FailedLanding {
                detail: text_from_value(detail, "detail")?,
            })
        }
        (other, _) => Err(format!("event has the unknown value {other:?}")),
    }
}

fn priority_from_value(value: &Value) -> Result<Priority, String> {
    match value.as_str() {
        Some("one") => Ok(Priority::One),
        Some("routine") => Ok(Priority::Routine),
        _ => Err(format!("priority has the unknown value {value}")),
    }
}
