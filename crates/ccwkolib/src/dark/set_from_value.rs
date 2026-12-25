use super::exact_fields::exact_fields;
use super::list_from_value::list_from_value;
use super::optional_text_from_value::optional_text_from_value;
use super::text_from_value::text_from_value;
use crate::sets::{LandingSet, SetMember};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn set_from_value(value: &Value) -> Result<LandingSet, String> {
    let [name, members, named_at, squashed, ended_at] = exact_fields(
        value,
        "set",
        ["name", "members", "named_at", "squashed", "ended_at"],
    )?;
    Ok(LandingSet {
        name: text_from_value(name, "name")?,
        members: list_from_value(members, "members", member_from_value)?,
        named_at: text_from_value(named_at, "named_at")?,
        squashed: squashed_from_value(squashed)?,
        ended_at: optional_text_from_value(ended_at, "ended_at")?,
    })
}

fn member_from_value(value: &Value) -> Result<SetMember, String> {
    let [group, work_order, released_at] =
        exact_fields(value, "member", ["group", "work_order", "released_at"])?;
    Ok(SetMember {
        group: text_from_value(group, "group")?,
        work_order: text_from_value(work_order, "work_order")?,
        released_at: optional_text_from_value(released_at, "released_at")?,
    })
}

fn squashed_from_value(value: &Value) -> Result<BTreeMap<String, String>, String> {
    value
        .as_object()
        .ok_or("squashed is not an object")?
        .iter()
        .map(|(group, change)| Ok((group.clone(), text_from_value(change, "squashed")?)))
        .collect()
}
