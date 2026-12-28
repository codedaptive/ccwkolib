use super::ResultOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionResult {
    pub id: String,
    pub name: String,
    pub outcome: ResultOutcome,
    pub revision: String,
    pub scope: String,
    pub at: String,
    pub actor: String,
    pub evidence: Vec<String>,
    pub supersedes: Option<String>,
}
