use super::{apply, HistoryEntry, HistoryEvent, Partner, Priority, Removal, Report, State, Step, TestOutcome, WorkOrder};
use crate::scope::NeedEntry;

fn report() -> Report {
    Report { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec!["new evidence".into()] }
}

fn order(state: State) -> WorkOrder {
    WorkOrder { id: "id".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec!["src".into()],
        needs: vec![NeedEntry { at: "earlier".into(), path: "docs".into(), actor: "other".into() }],
        partners: vec![Partner { group: "A".into(), work_order: Some("a".into()), observed_revision: "rev".into() }],
        folder: Some("wo/lib/x".into()), state, history: vec![HistoryEntry { at: "earlier".into(),
            actor: "other".into(), event: HistoryEvent::Cut, priority: Priority::Routine, evidence: vec![] }],
        evidence: vec!["old evidence".into()], results: vec![] }
}

#[test]
fn second_join_is_refused() {
    let mut input = order(State::Joined);
    input.history.push(HistoryEntry { at: "earlier".into(), actor: "other".into(),
        event: HistoryEvent::Step(Step::Join { revision: "rev".into(), set: None }),
        priority: Priority::Routine, evidence: vec![] });
    assert_eq!(apply(&input, Step::Join { revision: "rev".into(), set: None }, report()).unwrap_err().rule, "already-joined");
}

#[test]
fn join_keeps_record_in_place() {
    let input = order(State::Cut);
    let output = apply(&input, Step::Join { revision: "joined-rev".into(), set: None }, report()).unwrap();
    assert_eq!(output.id, input.id);
    assert_eq!(output.group, input.group);
    assert_eq!(output.folder, input.folder);
    assert_eq!(output.goal, input.goal);
    assert_eq!(output.declared_paths, input.declared_paths);
    assert_eq!(output.needs, input.needs);
    assert_eq!(output.partners, input.partners);
    assert_eq!(output.state, State::Joined);
    assert_eq!(output.history.len(), input.history.len() + 1);
    assert_eq!(output.history.last(), Some(&HistoryEntry { at: "2026-12-25T00:00:00Z".into(),
        actor: "actor".into(), event: HistoryEvent::Step(Step::Join { revision: "joined-rev".into(), set: None }),
        priority: Priority::Routine, evidence: vec!["new evidence".into()] }));
    assert_eq!(output.evidence, vec!["old evidence", "new evidence"]);
}

#[test]
fn close_requires_push_read_back() {
    for (step, rule) in [
        (Step::Close { removal: Removal::Removed }, "transition-not-allowed"),
        (Step::PushVerified { pushed: "one".into(), remote: "two".into() }, "evidence-missing"),
        (Step::PushVerified { pushed: "  ".into(), remote: "  ".into() }, "evidence-missing"),
    ] {
        assert_eq!(apply(&order(State::ZoneTested), step, report()).unwrap_err().rule, rule);
    }
    let pushed = apply(&order(State::ZoneTested), Step::PushVerified { pushed: "rev".into(), remote: "rev".into() }, report()).unwrap();
    assert_eq!(pushed.state, State::Pushed);
    assert_eq!(apply(&pushed, Step::Close { removal: Removal::Removed }, report()).unwrap().state, State::Closed);
}

#[test]
fn close_with_kept_folder_still_closes() {
    let result = apply(&order(State::Pushed), Step::Close { removal: Removal::Kept(vec!["target/".into(), "notes.txt".into()]) }, report()).unwrap();
    assert_eq!(result.state, State::Closed);
    assert_eq!(result.history.last().unwrap().event, HistoryEvent::Step(Step::Close { removal: Removal::Kept(vec!["target/".into(), "notes.txt".into()]) }));
    assert_eq!(apply(&order(State::Pushed), Step::Close { removal: Removal::Kept(vec![]) }, report()).unwrap_err().rule, "evidence-missing");
}

#[test]
fn failed_clean_still_closes_with_evidence() {
    let removal = Removal::Failed { error: "rm: target/: permission denied".into() };
    let result = apply(&order(State::Pushed), Step::Close { removal: removal.clone() }, report()).unwrap();
    assert_eq!(result.state, State::Closed);
    assert_eq!(result.history.last().unwrap().event, HistoryEvent::Step(Step::Close { removal }));
    assert_eq!(apply(&order(State::Pushed), Step::Close { removal: Removal::Failed { error: "  ".into() } }, report()).unwrap_err().rule, "evidence-missing");
}

#[test]
fn second_close_keeps_saved_record() {
    let input = order(State::Closed);
    for removal in [Removal::Removed, Removal::Kept(vec![]), Removal::Failed { error: "x".into() }] {
        assert_eq!(apply(&input, Step::Close { removal: removal.clone() }, report()), Ok(input.clone()), "{removal:?}");
    }
}

#[test]
fn second_withdraw_keeps_saved_record() {
    let input = order(State::Withdrawn);
    for reason in ["superseded", "  "] {
        assert_eq!(apply(&input, Step::Withdraw { reason: reason.into() }, report()), Ok(input.clone()), "{reason:?}");
    }
}

#[test]
fn zone_test_pass_and_withdraw_follow_the_table() {
    let tested = |revision: &str, outcome| Step::ZoneTestPass { revision: revision.into(), outcome };
    let withdraw = |reason: &str| Step::Withdraw { reason: reason.into() };
    for (state, step, expected) in [
        (State::Joined, tested("joined-rev", TestOutcome::Passed), Ok(State::ZoneTested)),
        (State::Joined, tested("joined-rev", TestOutcome::Failed), Err("evidence-missing")),
        (State::Joined, tested("other-rev", TestOutcome::Passed), Err("evidence-missing")),
        (State::Joined, withdraw("superseded"), Ok(State::Withdrawn)),
        (State::Joined, withdraw("  "), Err("evidence-missing")),
        (State::Pushed, withdraw("superseded"), Err("transition-not-allowed")),
        (State::Closed, withdraw("superseded"), Err("transition-not-allowed")),
        (State::Withdrawn, Step::Close { removal: Removal::Removed }, Err("transition-not-allowed")),
    ] {
        let mut input = order(state);
        input.history.push(HistoryEntry { at: "earlier".into(), actor: "other".into(),
            event: HistoryEvent::Step(Step::Join { revision: "joined-rev".into(), set: None }),
            priority: Priority::Routine, evidence: vec![] });
        let result = apply(&input, step.clone(), report());
        match expected {
            Ok(next) => {
                let output = result.unwrap();
                assert_eq!(output.state, next, "{state:?} {step:?}");
                assert_eq!(output.history.len(), 3, "{state:?} {step:?}");
                assert_eq!(output.history.last(), Some(&HistoryEntry { at: "2026-12-25T00:00:00Z".into(),
                    actor: "actor".into(), event: HistoryEvent::Step(step),
                    priority: Priority::Routine, evidence: vec!["new evidence".into()] }));
            }
            Err(rule) => {
                assert_eq!(result.unwrap_err().rule, rule, "{state:?} {step:?}");
            }
        }
    }
}
