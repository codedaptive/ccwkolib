use std::collections::BTreeMap;

use super::TransitionPolicy;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub transitions: BTreeMap<String, TransitionPolicy>,
    pub reporters: BTreeMap<String, Vec<String>>,
}
