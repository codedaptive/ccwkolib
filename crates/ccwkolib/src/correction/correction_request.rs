use super::RejectionEntry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionRequest {
    pub root: String,
    pub submission_id: String,
    pub attempt_of: Option<String>,
    pub revision: String,
    pub threshold: u64,
    pub history: Vec<RejectionEntry>,
}
