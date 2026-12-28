use super::ItemVerdict;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub eligible: bool,
    pub requirements: Vec<ItemVerdict>,
    pub missing: Vec<String>,
    pub failed: Vec<String>,
    pub held: Vec<String>,
    pub stale: Vec<String>,
}
