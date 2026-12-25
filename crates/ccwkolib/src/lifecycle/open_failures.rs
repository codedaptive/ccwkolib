use super::{Priority, WorkOrder};

pub fn open_failures(orders: &[WorkOrder]) -> Vec<WorkOrder> {
    orders
        .iter()
        .filter(|order| {
            order
                .history
                .last()
                .is_some_and(|entry| entry.priority == Priority::One)
        })
        .cloned()
        .collect()
}
