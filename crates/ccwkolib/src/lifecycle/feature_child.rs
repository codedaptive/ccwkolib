use super::State;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureChild {
    pub id: String,
    pub group: String,
    pub state: State,
    pub dependencies: Vec<String>,
    pub unmet_dependencies: Vec<String>,
    pub cleanup_pending: bool,
}
