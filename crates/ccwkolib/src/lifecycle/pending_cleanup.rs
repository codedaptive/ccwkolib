#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCleanup {
    pub id: String,
    pub group: String,
    pub error: String,
}
