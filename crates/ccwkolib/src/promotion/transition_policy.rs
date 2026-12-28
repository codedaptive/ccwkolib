use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionPolicy {
    pub default: Vec<String>,
    pub parents: BTreeMap<String, Vec<String>>,
}
