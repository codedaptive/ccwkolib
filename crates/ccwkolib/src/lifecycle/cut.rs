use super::{
    check_cut_request, check_dependencies, CutRequest, HistoryEntry, HistoryEvent, Partner,
    Priority, Refusal, Report, State, Step, WorkOrder,
};

pub fn cut(
    existing: &[WorkOrder],
    request: CutRequest,
    report: Report,
) -> Result<WorkOrder, Refusal> {
    let checked = check_cut_request(&request, &report)?;
    require_unused_id(existing, &request.id)?;
    check_dependencies(existing, &request)?;
    let inherited = match &request.attempt_of {
        Some(id) => predecessor_partners(existing, id, &request.group)?,
        None => Vec::new(),
    };
    Ok(WorkOrder {
        id: request.id,
        group: request.group,
        parent: request.parent,
        dependencies: request.dependencies,
        attempt_of: request.attempt_of,
        goal: checked.goal,
        done_when: checked.done_when,
        declared_paths: checked.declared_paths,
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
        results: vec![],
    })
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

fn refusal(rule: &str, reason: impl Into<String>) -> Refusal {
    Refusal {
        rule: rule.to_string(),
        reason: reason.into(),
    }
}
