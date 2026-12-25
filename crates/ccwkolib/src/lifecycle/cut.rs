use super::{
    check_id, require_report, CutRequest, HistoryEntry, HistoryEvent, Partner, Priority, Refusal,
    Report, State, Step, WorkOrder,
};
use crate::scope::{check_paths, clean_path};

pub fn cut(
    existing: &[WorkOrder],
    request: CutRequest,
    report: Report,
) -> Result<WorkOrder, Refusal> {
    require_report(&report)?;
    check_id(&request.id)?;
    let goal = required_text(request.goal, "goal")?;
    let done_when = required_text(request.done_when, "done_when")?;
    require_unused_id(existing, &request.id)?;
    let inherited = match &request.attempt_of {
        Some(id) => predecessor_partners(existing, id, &request.group)?,
        None => Vec::new(),
    };
    let declared_paths = clean_declared(&request.declared_paths)?;
    Ok(WorkOrder {
        id: request.id,
        group: request.group,
        parent: request.parent,
        attempt_of: request.attempt_of,
        goal,
        done_when,
        declared_paths,
        needs: Vec::new(),
        partners: request.partners.unwrap_or(inherited),
        folder: request.folder,
        state: State::Cut,
        history: vec![HistoryEntry {
            at: report.at,
            actor: report.actor,
            event: HistoryEvent::Cut,
            priority: Priority::Routine,
            evidence: report.evidence.clone(),
        }],
        evidence: report.evidence,
    })
}

fn required_text(text: Option<String>, field: &str) -> Result<String, Refusal> {
    text.filter(|text| !text.trim().is_empty())
        .ok_or_else(|| refusal("missing-goal-or-done", format!("{field} is missing or blank")))
}

fn require_unused_id(existing: &[WorkOrder], id: &str) -> Result<(), Refusal> {
    if existing.iter().any(|order| order.id == id) {
        let reason = format!("work order {id:?} already exists");
        return Err(refusal("record-exists", reason));
    }
    match existing.iter().find(|order| order.id.eq_ignore_ascii_case(id)) {
        Some(order) => {
            let reason = format!("id {id:?} differs only in case from work order {:?}", order.id);
            Err(refusal("id-clash", reason))
        }
        None => Ok(()),
    }
}

fn predecessor_partners(
    existing: &[WorkOrder],
    id: &str,
    group: &str,
) -> Result<Vec<Partner>, Refusal> {
    let Some(prior) = existing.iter().find(|order| order.id == id) else {
        let reason = format!("attempt_of names {id:?}, which is not in the store");
        return Err(refusal("attempt-unknown", reason));
    };
    if prior.group != group {
        let reason = format!("attempt_of names {id:?} in group {:?}, not {group:?}", prior.group);
        return Err(refusal("attempt-other-group", reason));
    }
    if !matches!(prior.state, State::Closed | State::Withdrawn) {
        let reason = format!("attempt_of names {id:?}, which is still {:?}", prior.state);
        return Err(refusal("attempt-still-open", reason));
    }
    let joined = prior
        .history
        .iter()
        .any(|entry| matches!(entry.event, HistoryEvent::Step(Step::Join { .. })));
    Ok(if joined { prior.partners.clone() } else { Vec::new() })
}

fn clean_declared(paths: &[String]) -> Result<Vec<String>, Refusal> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    check_paths(paths, clean_path).map_err(|refused| {
        let reasons: Vec<String> = refused.into_iter().map(|path| path.reason).collect();
        refusal("bad-path", reasons.join("; "))
    })
}

fn refusal(rule: &str, reason: impl Into<String>) -> Refusal {
    Refusal {
        rule: rule.to_string(),
        reason: reason.into(),
    }
}
