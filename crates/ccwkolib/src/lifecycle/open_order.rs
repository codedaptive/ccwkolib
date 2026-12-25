use super::{LastOutcomes, WorkOrder};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenOrder {
    pub order: WorkOrder,
    pub last_outcomes: LastOutcomes,
    pub gaps: Vec<String>,
}
