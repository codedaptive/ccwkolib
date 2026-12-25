use super::list_from_value::list_from_value;
use super::text_from_value::text_from_value;
use serde_json::Value;

pub(crate) fn texts_from_value(value: &Value, key: &str) -> Result<Vec<String>, String> {
    list_from_value(value, key, |item| text_from_value(item, key))
}
