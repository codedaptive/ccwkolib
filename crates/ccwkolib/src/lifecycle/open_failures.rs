use super::{HistoryEvent, Step, WorkOrder};

pub fn open_failures(orders: &[WorkOrder]) -> Vec<WorkOrder> {
    orders
        .iter()
        .filter(|order| has_open_failure(order, orders))
        .cloned()
        .collect()
}

fn has_open_failure(order: &WorkOrder, orders: &[WorkOrder]) -> bool {
    order.history.iter().enumerate().any(|(index, entry)| {
        if !matches!(entry.event, HistoryEvent::FailedLanding { .. }) {
            return false;
        }
        let closed_then = order.history[..index]
            .iter()
            .any(|earlier| matches!(earlier.event, HistoryEvent::Step(Step::Close { .. })));
        if closed_then {
            return !orders
                .iter()
                .any(|other| other.attempt_of.as_deref() == Some(order.id.as_str()));
        }
        !order.history[index + 1..].iter().any(|later| {
            matches!(
                later.event,
                HistoryEvent::Step(Step::PushVerified { .. } | Step::Withdraw { .. })
            )
        })
    })
}
