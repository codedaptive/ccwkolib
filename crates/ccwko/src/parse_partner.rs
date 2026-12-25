use crate::{usage_reply, Reply};
use ccwkolib::Partner;
use serde_json::Value;

pub(crate) fn parse_partner(text: &str) -> Result<Partner, Reply> {
    partner_from_text(text).ok_or_else(|| {
        usage_reply(&format!(
            "--partner needs a JSON object with text group and observed_revision, \
             and work_order as text when given: {text}"
        ))
    })
}

fn partner_from_text(text: &str) -> Option<Partner> {
    let value: Value = serde_json::from_str(text).ok()?;
    let work_order = match value.get("work_order") {
        None | Some(Value::Null) => None,
        Some(given) => Some(given.as_str()?.to_string()),
    };
    Some(Partner {
        group: value.get("group")?.as_str()?.to_string(),
        work_order,
        observed_revision: value.get("observed_revision")?.as_str()?.to_string(),
    })
}
