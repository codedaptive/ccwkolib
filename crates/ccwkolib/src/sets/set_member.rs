#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetMember {
    pub group: String,
    pub work_order: String,
    pub released_at: Option<String>,
}
