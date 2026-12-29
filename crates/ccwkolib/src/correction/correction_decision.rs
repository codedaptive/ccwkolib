use super::CorrectionDisposition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionDecision {
    pub number: u64,
    pub successor: String,
    pub disposition: CorrectionDisposition,
    pub replay: bool,
}
