use std::collections::BTreeMap;

use super::SetMember;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandingSet {
    pub name: String,
    pub members: Vec<SetMember>,
    pub named_at: String,
    pub squashed: BTreeMap<String, String>,
    pub ended_at: Option<String>,
}
