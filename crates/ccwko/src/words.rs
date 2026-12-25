use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Words {
    pub(crate) positionals: Vec<String>,
    pub(crate) flags: BTreeMap<String, Vec<String>>,
}
