use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revisions {
    pub default: String,
    pub by_name: BTreeMap<String, String>,
}
