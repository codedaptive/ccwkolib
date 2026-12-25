use super::{HistoryEntry, HistoryEvent, LastOutcomes, OpenOrder, State, Step, WorkOrder};
use crate::scope::gaps;

pub fn open_orders(orders: &[WorkOrder]) -> Vec<OpenOrder> {
    orders
        .iter()
        .filter(|order| !matches!(order.state, State::Closed | State::Withdrawn))
        .map(|order| OpenOrder {
            order: order.clone(),
            last_outcomes: last_outcomes(&order.history),
            gaps: gaps(&order.declared_paths, &order.needs),
        })
        .collect()
}

fn last_outcomes(history: &[HistoryEntry]) -> LastOutcomes {
    let last = |wanted: fn(&HistoryEvent) -> bool| {
        history
            .iter()
            .rev()
            .find(|entry| wanted(&entry.event))
            .cloned()
    };
    LastOutcomes {
        join: last(|event| matches!(event, HistoryEvent::Step(Step::Join { .. }))),
        zone_test: last(|event| matches!(event, HistoryEvent::Step(Step::ZoneTestPass { .. }))),
        push: last(|event| matches!(event, HistoryEvent::Step(Step::PushVerified { .. }))),
        failed_landing: last(|event| matches!(event, HistoryEvent::FailedLanding { .. })),
    }
}
