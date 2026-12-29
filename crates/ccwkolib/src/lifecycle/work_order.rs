use super::{HistoryEntry, Partner, PromotionResult, State};
use crate::scope::NeedEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkOrder {
    pub id: String,
    pub group: String,
    pub parent: Option<String>,
    pub dependencies: Vec<String>,
    pub attempt_of: Option<String>,
    pub goal: String,
    pub done_when: String,
    pub declared_paths: Vec<String>,
    pub needs: Vec<NeedEntry>,
    pub partners: Vec<Partner>,
    pub folder: Option<String>,
    pub state: State,
    pub history: Vec<HistoryEntry>,
    pub evidence: Vec<String>,
    pub results: Vec<PromotionResult>,
}
