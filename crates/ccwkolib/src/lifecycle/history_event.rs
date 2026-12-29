use super::Step;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryEvent {
    Cut,
    Step(Step),
    FailedLanding { detail: String },
    CleanupResolved,
    DependencyAdded(String),
}
