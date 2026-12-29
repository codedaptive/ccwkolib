use super::{open_failures, record_failed_landing, HistoryEntry, HistoryEvent, Priority, Removal, Report, State, Step, TestOutcome, WorkOrder};

fn order(id: &str) -> WorkOrder {
    WorkOrder { id: id.into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![], needs: vec![],
        partners: vec![], folder: None, state: State::Pushed, history: vec![], evidence: vec![], results: vec![] }
}

#[test]
fn failed_landing_is_priority_one() {
    let failed = record_failed_landing(&order("failed"), "conflict".into(), Report {
        at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec!["proof".into()] }).unwrap();
    assert_eq!(failed.state, State::Pushed);
    assert_eq!(failed.history.last().unwrap().priority, Priority::One);
    assert_eq!(failed.history.last().unwrap().event, HistoryEvent::FailedLanding { detail: "conflict".into() });
    assert_eq!(open_failures(&[order("first"), failed.clone(), order("last")]), vec![failed]);
    for (at, actor) in [("2026-12-25T00:00:00Z", "  "), ("  ", "actor")] {
        let refused = record_failed_landing(&order("blank"), "conflict".into(), Report {
            at: at.into(), actor: actor.into(), evidence: vec![] });
        assert_eq!(refused.unwrap_err().rule, "evidence-missing", "{at:?} {actor:?}");
    }
}

fn entry(event: HistoryEvent) -> HistoryEntry {
    let priority = if matches!(event, HistoryEvent::FailedLanding { .. }) {
        Priority::One
    } else {
        Priority::Routine
    };
    HistoryEntry { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), event, priority, evidence: vec![] }
}

fn timed(at: &str, event: HistoryEvent) -> HistoryEntry {
    let mut result = entry(event);
    result.at = at.into();
    result
}

fn failure() -> HistoryEvent {
    HistoryEvent::FailedLanding { detail: "conflict".into() }
}

fn push() -> HistoryEvent {
    HistoryEvent::Step(Step::PushVerified { pushed: "rev".into(), remote: "rev".into() })
}

fn close() -> HistoryEvent {
    HistoryEvent::Step(Step::Close { removal: Removal::Removed })
}

fn join() -> HistoryEvent {
    HistoryEvent::Step(Step::Join { revision: "rev".into(), set: None })
}

fn zone_test() -> HistoryEvent {
    HistoryEvent::Step(Step::ZoneTestPass { revision: "rev".into(), outcome: TestOutcome::Passed })
}

fn with_history(id: &str, events: Vec<HistoryEvent>) -> WorkOrder {
    let mut result = order(id);
    result.history = events.into_iter().map(entry).collect();
    result
}

#[test]
fn failure_cleared_by_later_push_verified() {
    for (label, events, expected_open) in [
        ("push after failure", vec![failure(), push()], false),
        ("push before failure", vec![push(), failure()], true),
    ] {
        let input = with_history("A", events);
        let expected = if expected_open { vec![input.clone()] } else { vec![] };
        assert_eq!(open_failures(&[input]), expected, "{label}");
    }
}

#[test]
fn failure_cleared_by_withdraw() {
    let input = with_history("A", vec![failure(), HistoryEvent::Step(Step::Withdraw { reason: "superseded".into() })]);
    assert_eq!(open_failures(&[input]), Vec::<WorkOrder>::new(), "withdraw after failure");
}

#[test]
fn closed_order_failure_cleared_by_successor_cut() {
    let closed = with_history("A", vec![HistoryEvent::Cut, join(), zone_test(), push(), close(), failure()]);
    let mut successor = order("B");
    successor.attempt_of = Some("A".into());
    successor.history = vec![entry(HistoryEvent::Cut)];
    let mut unrelated = order("C");
    unrelated.attempt_of = Some("other".into());
    for (label, input, expected) in [
        ("closed failure without successor", vec![closed.clone()], vec![closed.clone()]),
        ("closed failure with successor", vec![closed.clone(), successor], vec![]),
        ("closed failure with unrelated attempt", vec![closed.clone(), unrelated], vec![closed]),
    ] {
        assert_eq!(open_failures(&input), expected, "{label}");
    }
}

#[test]
fn failure_before_close_cleared_by_successor() {
    let before_close = with_history("A-prime", vec![HistoryEvent::Cut, join(), zone_test(), push(), failure(), close()]);
    let mut successor_prime = order("B-prime");
    successor_prime.attempt_of = Some("A-prime".into());
    successor_prime.history = vec![entry(HistoryEvent::Cut)];
    assert_eq!(open_failures(&[before_close, successor_prime]), Vec::<WorkOrder>::new(), "failure before close with successor");
}

#[test]
fn failure_after_successor_cut_stays_open() {
    for (label, failure_at, successor_history, expected_open) in [
        ("failure at successor cut", "2026-12-25T02:00:00Z", vec![timed("2026-12-25T02:00:00Z", HistoryEvent::Cut)], false),
        ("failure after successor cut stays open", "2026-12-25T03:00:00Z", vec![timed("2026-12-25T02:00:00Z", HistoryEvent::Cut)], true),
        ("successor without cut entry clears nothing", "2026-12-25T00:30:00Z", vec![], true),
    ] {
        let mut closed = order("A");
        closed.history = vec![
            timed("2026-12-25T00:00:00Z", HistoryEvent::Cut),
            timed("2026-12-25T01:00:00Z", close()),
            timed(failure_at, failure()),
        ];
        let mut successor = order("B");
        successor.attempt_of = Some("A".into());
        successor.history = successor_history;
        let expected = if expected_open { vec![closed.clone()] } else { vec![] };
        assert_eq!(open_failures(&[closed, successor]), expected, "{label}");
    }
}

#[test]
fn failure_stays_open_after_other_entries() {
    for (label, events) in [
        ("join", vec![failure(), join()]),
        ("zone test", vec![failure(), zone_test()]),
        ("another failure", vec![failure(), failure()]),
        ("new failure after clearing push", vec![failure(), push(), failure()]),
    ] {
        let input = with_history("A", events);
        let output = open_failures(std::slice::from_ref(&input));
        assert_eq!(output, vec![input.clone()], "{label}");
        assert_eq!(output[0].history, input.history, "history unchanged: {label}");
    }
}

#[test]
fn failure_cleared_by_push_stays_cleared_after_close() {
    let input = with_history("A", vec![HistoryEvent::Cut, join(), zone_test(), failure(), push(), close()]);
    assert_eq!(open_failures(&[input]), Vec::<WorkOrder>::new(), "push clears failure before close");
}
