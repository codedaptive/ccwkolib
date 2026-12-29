use std::collections::BTreeSet;

use super::{
    check_dependencies, check_id, require_report, CutRequest, HistoryEntry, HistoryEvent, Priority,
    Refusal, Report, State, WorkOrder,
};

pub fn add_dependency(
    orders: &[WorkOrder],
    consumer: &str,
    producer: &str,
    report: Report,
) -> Result<WorkOrder, Refusal> {
    check_id(consumer)?;
    check_id(producer)?;
    require_report(&report)?;
    let Some(order) = orders.iter().find(|order| order.id == consumer) else {
        let reason = format!("work order {consumer:?} is not in the store");
        return Err(refusal("not-found", reason));
    };
    let mut updated = order.clone();
    if order.dependencies.iter().any(|id| id == producer) {
        return Ok(updated);
    }
    check_edge(orders, order, producer)?;
    updated.dependencies.push(producer.into());
    updated.history.push(HistoryEntry {
        at: report.at,
        actor: report.actor,
        event: HistoryEvent::DependencyAdded(producer.into()),
        priority: Priority::Routine,
        evidence: report.evidence,
    });
    Ok(updated)
}

fn check_edge(orders: &[WorkOrder], consumer: &WorkOrder, producer: &str) -> Result<(), Refusal> {
    if matches!(consumer.state, State::Closed | State::Withdrawn) {
        let reason = format!("add-dependency is not allowed in state {:?}", consumer.state);
        return Err(refusal("transition-not-allowed", reason));
    }
    let request = CutRequest {
        id: consumer.id.clone(),
        group: consumer.group.clone(),
        parent: consumer.parent.clone(),
        dependencies: vec![producer.into()],
        attempt_of: None,
        goal: None,
        done_when: None,
        declared_paths: vec![],
        partners: None,
        folder: None,
    };
    check_dependencies(orders, &request)?;
    if reaches(orders, producer, &consumer.id) {
        let reason = format!("dependency {producer:?} would make a cycle");
        return Err(refusal("bad-dependency", reason));
    }
    Ok(())
}

fn reaches<'a>(orders: &'a [WorkOrder], from: &'a str, target: &str) -> bool {
    let mut pending = vec![from];
    let mut seen = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if id == target {
            return true;
        }
        if seen.insert(id) {
            let edges = orders.iter().filter(|order| order.id == id);
            pending.extend(edges.flat_map(|order| order.dependencies.iter().map(String::as_str)));
        }
    }
    false
}

fn refusal(rule: &str, reason: String) -> Refusal {
    Refusal {
        rule: rule.into(),
        reason,
    }
}
