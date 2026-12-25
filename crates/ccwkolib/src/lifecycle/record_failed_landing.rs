use super::{require_report, HistoryEntry, HistoryEvent, Priority, Refusal, Report, WorkOrder};

pub fn record_failed_landing(
    order: &WorkOrder,
    detail: String,
    report: Report,
) -> Result<WorkOrder, Refusal> {
    require_report(&report)?;
    let mut updated = order.clone();
    updated.evidence.extend_from_slice(&report.evidence);
    updated.history.push(HistoryEntry {
        at: report.at,
        actor: report.actor,
        event: HistoryEvent::FailedLanding { detail },
        priority: Priority::One,
        evidence: report.evidence,
    });
    Ok(updated)
}
