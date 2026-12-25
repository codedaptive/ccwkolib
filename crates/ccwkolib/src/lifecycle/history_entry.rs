use super::{HistoryEvent, Priority};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub at: String,
    pub actor: String,
    pub event: HistoryEvent,
    pub priority: Priority,
    pub evidence: Vec<String>,
}
