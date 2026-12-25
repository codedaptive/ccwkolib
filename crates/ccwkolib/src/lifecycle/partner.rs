#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partner {
    pub group: String,
    pub work_order: Option<String>,
    pub observed_revision: String,
}
