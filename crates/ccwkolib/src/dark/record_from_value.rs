use super::exact_fields::exact_fields;
use super::history_from_value::history_from_value;
use super::list_from_value::list_from_value;
use super::text_from_value::text_from_value;
use super::texts_from_value::texts_from_value;
use crate::lifecycle::{Partner, State, WorkOrder};
use crate::scope::NeedEntry;
use serde_json::Value;

pub(crate) fn record_from_value(value: &Value) -> Result<WorkOrder, String> {
    let [id, group, parent, attempt_of, goal, done_when, declared_paths, needs, partners, folder, state, history, evidence] =
        exact_fields(
            value,
            "record",
            [
                "id",
                "group",
                "parent",
                "attempt_of",
                "goal",
                "done_when",
                "declared_paths",
                "needs",
                "partners",
                "folder",
                "state",
                "history",
                "evidence",
            ],
        )?;
    Ok(WorkOrder {
        id: text_from_value(id, "id")?,
        group: text_from_value(group, "group")?,
        parent: optional_text(parent, "parent")?,
        attempt_of: optional_text(attempt_of, "attempt_of")?,
        goal: text_from_value(goal, "goal")?,
        done_when: text_from_value(done_when, "done_when")?,
        declared_paths: texts_from_value(declared_paths, "declared_paths")?,
        needs: list_from_value(needs, "needs", need_from_value)?,
        partners: list_from_value(partners, "partners", partner_from_value)?,
        folder: optional_text(folder, "folder")?,
        state: state_from_value(state)?,
        history: list_from_value(history, "history", history_from_value)?,
        evidence: texts_from_value(evidence, "evidence")?,
    })
}

fn optional_text(value: &Value, key: &str) -> Result<Option<String>, String> {
    if value.is_null() {
        return Ok(None);
    }
    text_from_value(value, key).map(Some)
}

fn need_from_value(value: &Value) -> Result<NeedEntry, String> {
    let [at, path, actor] = exact_fields(value, "need", ["at", "path", "actor"])?;
    Ok(NeedEntry {
        at: text_from_value(at, "at")?,
        path: text_from_value(path, "path")?,
        actor: text_from_value(actor, "actor")?,
    })
}

fn partner_from_value(value: &Value) -> Result<Partner, String> {
    let [group, work_order, observed_revision] = exact_fields(
        value,
        "partner",
        ["group", "work_order", "observed_revision"],
    )?;
    Ok(Partner {
        group: text_from_value(group, "group")?,
        work_order: optional_text(work_order, "work_order")?,
        observed_revision: text_from_value(observed_revision, "observed_revision")?,
    })
}

fn state_from_value(value: &Value) -> Result<State, String> {
    match value.as_str() {
        Some("cut") => Ok(State::Cut),
        Some("joined") => Ok(State::Joined),
        Some("zone_tested") => Ok(State::ZoneTested),
        Some("pushed") => Ok(State::Pushed),
        Some("closed") => Ok(State::Closed),
        Some("withdrawn") => Ok(State::Withdrawn),
        _ => Err(format!("state has the unknown value {value}")),
    }
}
