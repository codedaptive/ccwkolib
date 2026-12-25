use super::{record_value, set_value};
use crate::lifecycle::WorkOrder;
use crate::sets::{LandingSet, SetMember};
use serde_json::{json, Value};

pub fn set_members_value(set: &LandingSet, members: &[(SetMember, Option<WorkOrder>)]) -> Value {
    json!({
        "set": set_value(set),
        "members": members.iter().map(member_record_value).collect::<Vec<_>>(),
    })
}

fn member_record_value((member, record): &(SetMember, Option<WorkOrder>)) -> Value {
    json!({
        "group": member.group,
        "work_order": member.work_order,
        "record": record.as_ref().map(record_value),
    })
}
