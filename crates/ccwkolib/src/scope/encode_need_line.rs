use serde_json::Value;

use super::NeedEntry;

pub fn encode_need_line(entry: &NeedEntry) -> String {
    format!(
        r#"{{"time":{},"path":{},"actor":{}}}"#,
        Value::from(entry.at.as_str()),
        Value::from(entry.path.as_str()),
        Value::from(entry.actor.as_str()),
    )
}
