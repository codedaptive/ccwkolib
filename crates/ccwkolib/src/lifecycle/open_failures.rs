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
        let cleared_later = order.history[index + 1..].iter().any(|later| {
            matches!(
                later.event,
                HistoryEvent::Step(Step::PushVerified { .. } | Step::Withdraw { .. })
            )
        });
        if cleared_later {
            return false;
        }
        let closed = order
            .history
            .iter()
            .any(|any_entry| matches!(any_entry.event, HistoryEvent::Step(Step::Close { .. })));
        if closed {
            return !orders.iter().any(|other| {
                other.attempt_of.as_deref() == Some(order.id.as_str())
                    && cut_at(other).is_some_and(|cut| entry.at.as_str() <= cut)
            });
        }
        true
    })
}

fn cut_at(order: &WorkOrder) -> Option<&str> {
    order
        .history
        .iter()
        .find(|entry| matches!(entry.event, HistoryEvent::Cut))
        .map(|entry| entry.at.as_str())
}
