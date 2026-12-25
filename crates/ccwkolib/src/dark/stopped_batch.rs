use super::StoreError;
use crate::lifecycle::WorkOrder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoppedBatch {
    pub completed: Vec<WorkOrder>,
    pub error: StoreError,
}
