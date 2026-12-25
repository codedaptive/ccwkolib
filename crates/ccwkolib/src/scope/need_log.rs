use super::NeedEntry;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NeedLog {
    pub entries: Vec<NeedEntry>,
    pub unreadable: usize,
}
