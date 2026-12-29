use super::history_value::history_value;
use super::result_value::result_value;
use super::state_name::state_name;
use crate::lifecycle::{Partner, WorkOrder};
use crate::scope::NeedEntry;
use serde_json::{json, Value};

pub fn record_value(order: &WorkOrder) -> Value {
    let mut record = json!({
        "id": order.id,
        "group": order.group,
        "parent": order.parent,
        "attempt_of": order.attempt_of,
        "goal": order.goal,
        "done_when": order.done_when,
        "declared_paths": order.declared_paths,
        "needs": order.needs.iter().map(need_value).collect::<Vec<_>>(),
        "partners": order.partners.iter().map(partner_value).collect::<Vec<_>>(),
        "folder": order.folder,
        "state": state_name(order.state),
        "history": order.history.iter().map(history_value).collect::<Vec<_>>(),
        "evidence": order.evidence,
        "results": order.results.iter().map(result_value).collect::<Vec<_>>(),
    });
    if !order.dependencies.is_empty() {
        record["dependencies"] = json!(order.dependencies);
    }
    record
}

fn need_value(need: &NeedEntry) -> Value {
    json!({ "at": need.at, "path": need.path, "actor": need.actor })
}

fn partner_value(partner: &Partner) -> Value {
    json!({
        "group": partner.group,
        "work_order": partner.work_order,
        "observed_revision": partner.observed_revision,
    })
}
