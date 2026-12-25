use super::history_value::history_value;
use crate::lifecycle::{Partner, State, WorkOrder};
use crate::scope::NeedEntry;
use serde_json::{json, Value};

pub(crate) fn record_value(order: &WorkOrder) -> Value {
    json!({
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
    })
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

fn state_name(state: State) -> &'static str {
    match state {
        State::Cut => "cut",
        State::Joined => "joined",
        State::ZoneTested => "zone_tested",
        State::Pushed => "pushed",
        State::Closed => "closed",
        State::Withdrawn => "withdrawn",
    }
}
