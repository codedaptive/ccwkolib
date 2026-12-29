use super::cut_tests::{report, request};
use super::{add_dependency, cut, CutRequest, HistoryEntry, HistoryEvent, Priority, State, WorkOrder};

fn order(id: &str, parent: Option<&str>, dependencies: &[&str], state: State) -> WorkOrder {
    let request = CutRequest { id: id.into(), parent: parent.map(str::to_string), ..request() };
    let mut order = cut(&[], request, report()).unwrap();
    order.dependencies = dependencies.iter().map(|id| id.to_string()).collect();
    order.state = state;
    order
}

fn graph(consumer: State) -> Vec<WorkOrder> {
    vec![
        order("P", None, &[], State::Cut),
        order("Q", None, &[], State::Cut),
        order("A", Some("P"), &[], State::Cut),
        order("B", Some("P"), &[], consumer),
        order("C", Some("P"), &["B"], State::Cut),
        order("D", Some("P"), &["C"], State::Cut),
        order("F", Some("Q"), &[], State::Cut),
    ]
}

#[test]
fn add_dependency_appends_one_edge_and_history_entry_in_open_states() {
    for state in [State::Cut, State::Joined, State::ZoneTested, State::Pushed] {
        let orders = graph(state);
        let mut expected = orders[3].clone();
        expected.dependencies.push("A".into());
        expected.history.push(HistoryEntry {
            at: "2026-12-25T00:00:00Z".into(),
            actor: "actor".into(),
            event: HistoryEvent::DependencyAdded("A".into()),
            priority: Priority::Routine,
            evidence: vec!["proof".into()],
        });
        assert_eq!(add_dependency(&orders, "B", "A", report()), Ok(expected), "{state:?}");
    }
}

#[test]
fn add_dependency_replays_an_existing_edge_unchanged_in_every_state() {
    for state in [State::Cut, State::Closed, State::Withdrawn] {
        let mut orders = graph(state);
        orders[3].dependencies.push("A".into());
        let mut retry = report();
        retry.actor = "another".into();
        assert_eq!(add_dependency(&orders, "B", "A", retry), Ok(orders[3].clone()), "{state:?}");
    }
}

#[test]
fn add_dependency_refuses_by_rule() {
    for (label, state, consumer, producer, rule) in [
        ("closed", State::Closed, "B", "A", "transition-not-allowed"),
        ("withdrawn", State::Withdrawn, "B", "A", "transition-not-allowed"),
        ("absent consumer", State::Cut, "missing", "A", "not-found"),
        ("absent producer", State::Cut, "B", "missing", "bad-dependency"),
        ("foreign producer", State::Cut, "B", "F", "bad-dependency"),
        ("self", State::Cut, "B", "B", "bad-dependency"),
        ("direct cycle", State::Cut, "B", "C", "bad-dependency"),
        ("transitive cycle", State::Cut, "B", "D", "bad-dependency"),
        ("malformed consumer", State::Cut, "bad/id", "A", "bad-id"),
        ("malformed producer", State::Cut, "B", "bad/id", "bad-id"),
    ] {
        let outcome = add_dependency(&graph(state), consumer, producer, report());
        assert_eq!(outcome.map_err(|refusal| refusal.rule), Err(rule.to_string()), "{label}");
    }
}
