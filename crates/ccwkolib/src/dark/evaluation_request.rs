use crate::promotion::Revisions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationRequest {
    pub transition: String,
    pub parent: String,
    pub scope: String,
    pub revisions: Revisions,
    pub policy: String,
    pub results: Option<String>,
}
