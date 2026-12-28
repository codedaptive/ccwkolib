use super::{AlternativeVerdict, ItemStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemVerdict {
    pub requirement: String,
    pub status: ItemStatus,
    pub alternatives: Vec<AlternativeVerdict>,
}
