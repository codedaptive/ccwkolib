#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub at: String,
    pub actor: String,
    pub evidence: Vec<String>,
}
