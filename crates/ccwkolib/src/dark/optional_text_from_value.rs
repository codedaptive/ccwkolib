use super::text_from_value::text_from_value;
use serde_json::Value;

pub(crate) fn optional_text_from_value(value: &Value, key: &str) -> Result<Option<String>, String> {
    if value.is_null() {
        return Ok(None);
    }
    text_from_value(value, key).map(Some)
}
