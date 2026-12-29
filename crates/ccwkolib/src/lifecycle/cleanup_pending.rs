use super::{pending_cleanup_error, PendingCleanup, WorkOrder};

pub fn cleanup_pending(orders: &[WorkOrder]) -> Vec<PendingCleanup> {
    let mut pending: Vec<PendingCleanup> = orders
        .iter()
        .filter_map(|order| {
            pending_cleanup_error(order).map(|error| PendingCleanup {
                id: order.id.clone(),
                group: order.group.clone(),
                error: error.into(),
            })
        })
        .collect();
    pending.sort_by(|left, right| left.id.cmp(&right.id));
    pending
}
