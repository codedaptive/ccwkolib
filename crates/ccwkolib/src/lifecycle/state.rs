#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Cut,
    Joined,
    ZoneTested,
    Pushed,
    Closed,
    Withdrawn,
}
