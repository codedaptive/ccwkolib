use super::{check_time, evidence_missing, Refusal, Report};

pub(crate) fn require_report(report: &Report) -> Result<(), Refusal> {
    if report.at.trim().is_empty() || report.actor.trim().is_empty() {
        return Err(evidence_missing("the report has no time or no actor"));
    }
    check_time(&report.at)
}
