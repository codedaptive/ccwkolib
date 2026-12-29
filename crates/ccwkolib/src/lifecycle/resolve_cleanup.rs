use super::{
    pending_cleanup_error, require_report, HistoryEntry, HistoryEvent, Priority, Refusal, Report,
    WorkOrder,
};

pub fn resolve_cleanup(order: &WorkOrder, report: Report) -> Result<WorkOrder, Refusal> {
    require_report(&report)?;
    let mut updated = order.clone();
    if pending_cleanup_error(order).is_none() {
        return Ok(updated);
    }
    updated.evidence.extend_from_slice(&report.evidence);
    updated.history.push(HistoryEntry {
        at: report.at,
        actor: report.actor,
        event: HistoryEvent::CleanupResolved,
        priority: Priority::Routine,
        evidence: report.evidence,
    });
    Ok(updated)
}
