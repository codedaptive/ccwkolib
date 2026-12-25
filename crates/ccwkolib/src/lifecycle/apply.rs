use super::{
    HistoryEntry, HistoryEvent, Priority, Refusal, Removal, Report, State, Step, TestOutcome,
    WorkOrder,
};

pub fn apply(order: &WorkOrder, step: Step, report: Report) -> Result<WorkOrder, Refusal> {
    if blank(&report.at) || blank(&report.actor) {
        return Err(evidence_missing("the report has no time or no actor"));
    }
    let state = next_state(order, &step)?;
    if let Some(reason) = evidence_gap(order, &step) {
        return Err(evidence_missing(reason));
    }
    let mut updated = order.clone();
    updated.state = state;
    updated.evidence.extend_from_slice(&report.evidence);
    updated.history.push(HistoryEntry {
        at: report.at,
        actor: report.actor,
        event: HistoryEvent::Step(step),
        priority: Priority::Routine,
        evidence: report.evidence,
    });
    Ok(updated)
}

fn next_state(order: &WorkOrder, step: &Step) -> Result<State, Refusal> {
    if matches!(step, Step::Join { .. }) && joined_revision(order).is_some() {
        return Err(Refusal {
            rule: "already-joined".to_string(),
            reason: format!("work order {:?} has already joined", order.id),
        });
    }
    match (step, order.state) {
        (Step::Join { .. }, State::Cut) => Ok(State::Joined),
        (Step::ZoneTestPass { .. }, State::Joined) => Ok(State::ZoneTested),
        (Step::PushVerified { .. }, State::ZoneTested) => Ok(State::Pushed),
        (Step::Close { .. }, State::Pushed) => Ok(State::Closed),
        (Step::Withdraw { .. }, State::Cut | State::Joined) => Ok(State::Withdrawn),
        _ => Err(Refusal {
            rule: "transition-not-allowed".to_string(),
            reason: format!(
                "{} is not allowed from state {:?}",
                step_name(step),
                order.state
            ),
        }),
    }
}

fn evidence_gap(order: &WorkOrder, step: &Step) -> Option<&'static str> {
    let (missing, reason) = match step {
        Step::Join { revision } => (blank(revision), "the joined revision is blank"),
        Step::ZoneTestPass { revision, outcome } => (
            *outcome == TestOutcome::Failed || joined_revision(order) != Some(revision),
            "no passing zone test was reported for the joined revision",
        ),
        Step::PushVerified { pushed, remote } => (
            blank(pushed) || remote != pushed,
            "the pushed revision is blank or the remote revision differs from it",
        ),
        Step::Close { removal } => match removal {
            Removal::Removed => return None,
            Removal::Kept(entries) => (
                entries.is_empty(),
                "the folder was kept but no blocking entry is named",
            ),
            Removal::Failed { error } => {
                (blank(error), "the folder removal failed but no error is given")
            }
        },
        Step::Withdraw { reason } => (blank(reason), "the withdrawal has no reason"),
    };
    missing.then_some(reason)
}

fn joined_revision(order: &WorkOrder) -> Option<&String> {
    order.history.iter().rev().find_map(|entry| match &entry.event {
        HistoryEvent::Step(Step::Join { revision }) => Some(revision),
        _ => None,
    })
}

fn step_name(step: &Step) -> &'static str {
    match step {
        Step::Join { .. } => "join",
        Step::ZoneTestPass { .. } => "zone_test_pass",
        Step::PushVerified { .. } => "push_verified",
        Step::Close { .. } => "close",
        Step::Withdraw { .. } => "withdraw",
    }
}

fn evidence_missing(reason: &str) -> Refusal {
    Refusal {
        rule: "evidence-missing".to_string(),
        reason: reason.to_string(),
    }
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}
