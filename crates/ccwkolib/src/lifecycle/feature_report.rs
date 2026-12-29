use super::FeatureChild;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureReport {
    pub parent: String,
    pub children: Vec<FeatureChild>,
    pub parent_ready: bool,
}
