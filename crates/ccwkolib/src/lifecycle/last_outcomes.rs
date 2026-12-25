use super::HistoryEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastOutcomes {
    pub join: Option<HistoryEntry>,
    pub zone_test: Option<HistoryEntry>,
    pub push: Option<HistoryEntry>,
    pub failed_landing: Option<HistoryEntry>,
}
