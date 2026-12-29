use serde_json::Value;

use super::CorrectionDisposition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectionEntry {
    pub submission_id: String,
    pub revision: String,
    pub evidence: Value,
    pub at: String,
    pub number: Option<u64>,
    pub disposition: Option<CorrectionDisposition>,
}
