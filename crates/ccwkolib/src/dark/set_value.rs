use crate::sets::{LandingSet, SetMember};
use serde_json::{json, Value};

pub(crate) fn set_value(set: &LandingSet) -> Value {
    json!({
        "name": set.name,
        "members": set.members.iter().map(member_value).collect::<Vec<_>>(),
        "named_at": set.named_at,
        "squashed": set.squashed,
        "ended_at": set.ended_at,
    })
}

fn member_value(member: &SetMember) -> Value {
    json!({
        "group": member.group,
        "work_order": member.work_order,
        "released_at": member.released_at,
    })
}
