use super::AlternativeStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlternativeVerdict {
    pub name: String,
    pub revision: String,
    pub status: AlternativeStatus,
    pub result: Option<String>,
}
