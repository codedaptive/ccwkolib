use std::collections::BTreeSet;

use super::{pending_cleanup_error, FeatureChild, FeatureReport, Refusal, State, WorkOrder};

pub fn feature_status(orders: &[WorkOrder], parent: &str) -> Result<FeatureReport, Refusal> {
    if !orders.iter().any(|order| order.id == parent) {
        return Err(Refusal {
            rule: "not-found".into(),
            reason: format!("work order {parent:?} is not in the store"),
        });
    }
    let closed: BTreeSet<&str> = orders
        .iter()
        .filter(|order| order.state == State::Closed)
        .map(|order| order.id.as_str())
        .collect();
    let mut children: Vec<FeatureChild> = orders
        .iter()
        .filter(|order| order.id != parent && order.parent.as_deref() == Some(parent))
        .map(|order| feature_child(order, &closed))
        .collect();
    children.sort_by(|left, right| left.id.cmp(&right.id));
    let mut active = children
        .iter()
        .filter(|child| child.state != State::Withdrawn)
        .peekable();
    let parent_ready = active.peek().is_some()
        && active.all(|child| child.state == State::Closed && child.unmet_dependencies.is_empty());
    Ok(FeatureReport {
        parent: parent.into(),
        children,
        parent_ready,
    })
}

fn feature_child(order: &WorkOrder, closed: &BTreeSet<&str>) -> FeatureChild {
    let mut dependencies = order.dependencies.clone();
    dependencies.sort();
    let unmet_dependencies = dependencies
        .iter()
        .filter(|id| !closed.contains(id.as_str()))
        .cloned()
        .collect();
    FeatureChild {
        id: order.id.clone(),
        group: order.group.clone(),
        state: order.state,
        attempt_of: order.attempt_of.clone(),
        dependencies,
        unmet_dependencies,
        cleanup_pending: pending_cleanup_error(order).is_some(),
    }
}
