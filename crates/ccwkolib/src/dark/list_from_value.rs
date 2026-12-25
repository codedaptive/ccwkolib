use serde_json::Value;

pub(crate) fn list_from_value<T>(
    value: &Value,
    key: &str,
    item: impl Fn(&Value) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{key} is not an array"))?
        .iter()
        .map(item)
        .collect()
}
