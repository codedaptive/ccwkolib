#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlternativeStatus {
    Pass,
    Fail,
    Held,
    Stale,
    Missing,
}
