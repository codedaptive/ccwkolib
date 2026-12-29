use super::{HistoryEvent, Removal, Step, WorkOrder};

pub(crate) fn pending_cleanup_error(order: &WorkOrder) -> Option<&str> {
    order
        .history
        .iter()
        .rev()
        .take_while(|entry| entry.event != HistoryEvent::CleanupResolved)
        .find_map(|entry| match &entry.event {
            HistoryEvent::Step(Step::Close {
                removal: Removal::Failed { error },
            }) => Some(error.as_str()),
            _ => None,
        })
}
