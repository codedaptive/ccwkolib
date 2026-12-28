#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Satisfied,
    Failed,
    Held,
    Stale,
    Missing,
}
