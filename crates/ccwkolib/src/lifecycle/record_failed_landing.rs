use super::{HistoryEntry, HistoryEvent, Priority, Refusal, Report, WorkOrder};

pub fn record_failed_landing(
    order: &WorkOrder,
    detail: String,
    report: Report,
) -> Result<WorkOrder, Refusal> {
    if report.at.trim().is_empty() || report.actor.trim().is_empty() {
        return Err(Refusal {
            rule: "evidence-missing".to_string(),
            reason: "the report has no time or no actor".to_string(),
        });
    }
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
