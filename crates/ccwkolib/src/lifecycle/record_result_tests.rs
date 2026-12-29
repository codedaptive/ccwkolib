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
fn result_repeat_preserves_order_and_refuses_different_payloads() {
    let original = PromotionResult { evidence: vec!["a".into(), "b".into(), "a".into()], ..result("zt-1") };
    let later = PromotionResult { supersedes: Some("zt-1".into()), revision: "r2".into(), ..result("zt-2") };
    let input = WorkOrder { results: vec![original.clone(), later.clone()], ..order(State::Closed) };
    for (label, changed) in [
        ("name", PromotionResult { name: "review".into(), ..original.clone() }),
        ("outcome", PromotionResult { outcome: super::ResultOutcome::Fail, ..original.clone() }),
        ("revision", PromotionResult { revision: "other".into(), ..original.clone() }),
        ("scope", PromotionResult { scope: "other".into(), ..original.clone() }),
        ("time", PromotionResult { at: "2026-12-26T00:00:00Z".into(), ..original.clone() }),
        ("actor", PromotionResult { actor: "other".into(), ..original.clone() }),
        ("evidence order", PromotionResult { evidence: vec!["a".into(), "a".into(), "b".into()], ..original.clone() }),
        ("evidence duplicates", PromotionResult { evidence: vec!["a".into(), "b".into()], ..original.clone() }),
        ("supersedes", PromotionResult { supersedes: Some("zt-2".into()), ..original.clone() }),
    ] {
        assert_eq!(record_result(&input, changed).unwrap_err().rule, "result-exists", "{label}");
    }
    for (label, replay) in [("superseded", original), ("with supersedes", later)] {
        assert_eq!(record_result(&input, replay), Ok(input.clone()), "{label}");
    }
}
