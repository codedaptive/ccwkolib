use super::{check_paths, need_path, NeedEntry};
use crate::lifecycle::{Refusal, Report, WorkOrder};

pub fn add_needs(
    order: &WorkOrder,
    paths: &[String],
    report: &Report,
) -> Result<WorkOrder, Refusal> {
    if report.at.trim().is_empty() || report.actor.trim().is_empty() {
        return Err(Refusal {
            rule: "evidence-missing".to_string(),
            reason: "a need names its time and its actor".to_string(),
        });
    }
    if paths.is_empty() {
        return Err(Refusal {
            rule: "no-paths".to_string(),
            reason: "no path was given".to_string(),
        });
    }
    let clean = check_paths(paths, need_path).map_err(|refusals| Refusal {
        rule: "bad-path".to_string(),
        reason: refusals
            .into_iter()
            .map(|refusal| refusal.reason)
            .collect::<Vec<_>>()
            .join("; "),
    })?;
    let mut updated = order.clone();
    updated.needs.extend(clean.into_iter().map(|path| NeedEntry {
        at: report.at.clone(),
        path,
        actor: report.actor.clone(),
    }));
    Ok(updated)
}
