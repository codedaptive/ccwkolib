use super::check_new_result_tests::result;
use super::{record_result, HistoryEntry, HistoryEvent, Priority, PromotionResult, State, WorkOrder};

fn order(state: State) -> WorkOrder {
    WorkOrder { id: "wo-1".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![], needs: vec![],
        partners: vec![], folder: None, state, history: vec![HistoryEntry { at: "earlier".into(),
            actor: "other".into(), event: HistoryEvent::Cut, priority: Priority::Routine, evidence: vec![] }],
        evidence: vec!["old evidence".into()], results: vec![] }
}

#[test]
fn result_appended_not_replaced() {
    let second = PromotionResult { supersedes: Some("zt-1".into()), revision: "r2".into(), ..result("zt-2") };
    let once = record_result(&order(State::Joined), result("zt-1")).unwrap();
    let twice = record_result(&once, second.clone()).unwrap();
    assert_eq!(twice.results, vec![result("zt-1"), second]);
}

#[test]
fn result_changes_no_state() {
    for (label, state) in [
        ("cut", State::Cut),
        ("joined", State::Joined),
        ("zone_tested", State::ZoneTested),
        ("pushed", State::Pushed),
        ("closed", State::Closed),
        ("withdrawn", State::Withdrawn),
    ] {
        let expected = WorkOrder { results: vec![result("zt-1")], ..order(state) };
        assert_eq!(record_result(&order(state), result("zt-1")), Ok(expected), "{label}");
    }
}

#[test]
fn refused_result_leaves_order_unchanged() {
    let input = WorkOrder { results: vec![result("zt-1")], ..order(State::Closed) };
    let before = input.clone();
    assert_eq!(record_result(&input, result("zt-1")).unwrap_err().rule, "result-exists");
    assert_eq!(input, before);
}
