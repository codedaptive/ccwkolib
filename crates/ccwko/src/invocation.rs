use crate::Action;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub store: Option<String>,
    pub action: Action,
}
