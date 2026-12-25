use serde_json::Value;

pub fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}
