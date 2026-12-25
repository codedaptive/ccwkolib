use crate::{usage_reply, Reply};
use ccwkolib::SetMember;

pub(crate) fn parse_member(value: &str) -> Result<SetMember, Reply> {
    match value.split_once('/') {
        Some((group, work_order)) if !group.is_empty() && !work_order.is_empty() => Ok(SetMember {
            group: group.to_string(),
            work_order: work_order.to_string(),
            released_at: None,
        }),
        _ => Err(usage_reply(&format!(
            "--member is <group>/<work_order>, not {value}"
        ))),
    }
}
