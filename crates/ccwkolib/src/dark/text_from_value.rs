use serde_json::Value;

pub(crate) fn text_from_value(value: &Value, key: &str) -> Result<String, String> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("{key} is not a string"))
}
