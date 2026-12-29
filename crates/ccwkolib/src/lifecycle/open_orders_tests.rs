use super::{
    open_orders, HistoryEntry, HistoryEvent, LastOutcomes, OpenOrder, Priority, State, Step,
    TestOutcome, WorkOrder,
};
use crate::scope::NeedEntry;

fn order(id: &str, state: State) -> WorkOrder {
    WorkOrder { id: id.into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![], needs: vec![],
        partners: vec![], folder: None, state, history: vec![], evidence: vec![], results: vec![] }
}

fn entry(at: &str, event: HistoryEvent) -> HistoryEntry {
    HistoryEntry { at: at.into(), actor: "actor".into(), event, priority: Priority::Routine, evidence: vec![] }
}

fn need(path: &str) -> NeedEntry {
    NeedEntry { at: "2026-12-25T00:00:00Z".into(), path: path.into(), actor: "actor".into() }
}

#[test]
fn open_orders_carry_last_outcomes_and_gaps() {
    let join = entry("2026-12-25T01:00:00Z", HistoryEvent::Step(Step::Join { revision: "r1".into(), set: None }));
    let zone_test = entry("2026-12-25T02:00:00Z", HistoryEvent::Step(Step::ZoneTestPass {
        revision: "r1".into(), outcome: TestOutcome::Passed }));
    let first_failure = entry("2026-12-25T03:00:00Z", HistoryEvent::FailedLanding { detail: "first".into() });
    let last_failure = entry("2026-12-25T04:00:00Z", HistoryEvent::FailedLanding { detail: "last".into() });
    let push = entry("2026-12-25T05:00:00Z", HistoryEvent::Step(Step::PushVerified {
        pushed: "r1".into(), remote: "r1".into() }));

    let mut tested = order("tested", State::ZoneTested);
    tested.declared_paths = vec!["src".into()];
    tested.needs = vec![need("docs"), need("src"), need("tests"), need("docs")];
    tested.history = vec![entry("2026-12-25T00:00:00Z", HistoryEvent::Cut), join.clone(),
        zone_test.clone(), first_failure, last_failure.clone()];
    let mut pushed = order("pushed", State::Pushed);
    pushed.history = vec![push.clone()];
    let none = LastOutcomes { join: None, zone_test: None, push: None, failed_landing: None };

    for (label, input, expected) in [
        ("closed", order("closed", State::Closed), None),
        ("withdrawn", order("withdrawn", State::Withdrawn), None),
        ("cut", order("cut", State::Cut), Some((none.clone(), vec![]))),
        ("joined", order("joined", State::Joined), Some((none.clone(), vec![]))),
        ("tested", tested, Some((
            LastOutcomes { join: Some(join), zone_test: Some(zone_test), push: None,
                failed_landing: Some(last_failure) },
            vec!["docs".to_string(), "tests".to_string()],
        ))),
        ("pushed", pushed, Some((LastOutcomes { push: Some(push), ..none }, vec![]))),
    ] {
        let expected: Vec<OpenOrder> = expected.into_iter()
            .map(|(last_outcomes, gaps)| OpenOrder { order: input.clone(), last_outcomes, gaps })
            .collect();
        assert_eq!(open_orders(&[input]), expected, "{label}");
    }

    let ids: Vec<String> = open_orders(&[order("b", State::Cut), order("x", State::Closed), order("a", State::Joined)])
        .into_iter().map(|open| open.order.id).collect();
    assert_eq!(ids, ["b", "a"], "input order kept");
}
