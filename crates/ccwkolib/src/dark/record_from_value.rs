use super::exact_fields::exact_fields;
use super::history_from_value::history_from_value;
use super::list_from_value::list_from_value;
use super::optional_text_from_value::optional_text_from_value;
use super::result_from_value::result_from_value;
use super::text_from_value::text_from_value;
use super::texts_from_value::texts_from_value;
use crate::lifecycle::{Partner, PromotionResult, State, WorkOrder};
use crate::scope::NeedEntry;
use serde_json::Value;

pub(crate) fn record_from_value(value: &Value) -> Result<WorkOrder, String> {
    let mut fields = value.clone();
    let object = fields.as_object_mut().ok_or("record is not an object")?;
    let results = object.remove("results");
    let dependencies = object.remove("dependencies");
    let [id, group, parent, attempt_of, goal, done_when, declared_paths, needs, partners, folder, state, history, evidence] =
        exact_fields(
            &fields,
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
        parent: optional_text_from_value(parent, "parent")?,
        dependencies: dependencies
            .map(|list| texts_from_value(&list, "dependencies"))
            .transpose()?
            .unwrap_or_default(),
        attempt_of: optional_text_from_value(attempt_of, "attempt_of")?,
        goal: text_from_value(goal, "goal")?,
        done_when: text_from_value(done_when, "done_when")?,
        declared_paths: texts_from_value(declared_paths, "declared_paths")?,
        needs: list_from_value(needs, "needs", need_from_value)?,
        partners: list_from_value(partners, "partners", partner_from_value)?,
        folder: optional_text_from_value(folder, "folder")?,
        state: state_from_value(state)?,
        history: list_from_value(history, "history", history_from_value)?,
        evidence: texts_from_value(evidence, "evidence")?,
        results: results
            .map(|list| results_from_value(&list))
            .transpose()?
            .unwrap_or_default(),
    })
}

fn results_from_value(value: &Value) -> Result<Vec<PromotionResult>, String> {
    list_from_value(value, "results", |item| {
        result_from_value(item).map_err(|refusal| refusal.reason)
    })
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
        work_order: optional_text_from_value(work_order, "work_order")?,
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
