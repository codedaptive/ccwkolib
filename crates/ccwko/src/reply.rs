use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub code: i32,
    pub body: Value,
}
