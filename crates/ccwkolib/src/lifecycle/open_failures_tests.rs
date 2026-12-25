use super::{open_failures, record_failed_landing, HistoryEvent, Priority, Report, State, WorkOrder};

fn order(id: &str) -> WorkOrder {
    WorkOrder { id: id.into(), group: "lib".into(), parent: None, attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![], needs: vec![],
        partners: vec![], folder: None, state: State::Pushed, history: vec![], evidence: vec![] }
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
