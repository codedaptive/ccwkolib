#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removal {
    Removed,
    Kept(Vec<String>),
    Failed { error: String },
}
