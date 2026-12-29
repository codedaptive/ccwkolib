use ccwkolib::{ledger_feature, Answer, Ledger, MemoryStore, State, Store};
use serde_json::Value;
use super::scope_record;

pub fn run_feature(case: &Value) {
    for snapshot in case["snapshots"].as_array().unwrap() {
        let mut store = MemoryStore::default();
        for value in case["orders"].as_array().unwrap() {
            let mut order = scope_record(value);
            if value["state"] == "closed" || snapshot["closed"].as_array().unwrap().contains(&value["id"]) {
                order.state = State::Closed;
            }
            if snapshot["withdrawn"].as_array().is_some_and(|ids| ids.contains(&value["id"])) {
                order.state = State::Withdrawn;
            }
            store.write(&order).unwrap();
        }
        let ledger = Ledger::Enabled(store);
        let Answer::Done(report) = ledger_feature(&ledger, case["parent"].as_str().unwrap()) else {
            panic!("expected a feature report: {snapshot}");
        };
        assert_eq!(report.parent, "P");
        assert_eq!(report.parent_ready, snapshot["ready"].as_bool().unwrap());
        assert_eq!(report.children.len(), 4);
        for (index, (child, id, dependencies)) in report.children.iter().zip([
            ("A", vec![]), ("B", vec!["A"]), ("C", vec![]), ("D", vec!["B"]),
        ]).enumerate().map(|(i, (child, (id, deps)))| (i, (child, id, deps))) {
            assert_eq!(child.id, id);
            assert_eq!(child.group, "zone");
            assert_eq!(child.dependencies, dependencies);
            assert_eq!(serde_json::json!(child.unmet_dependencies), snapshot["unmet"][index]);
            assert!(!child.cleanup_pending);
            let expected = if snapshot["withdrawn"].as_array().is_some_and(|ids| ids.contains(&Value::String(id.into()))) {
                State::Withdrawn
            } else if snapshot["closed"].as_array().unwrap().contains(&Value::String(id.into())) {
                State::Closed
            } else {
                State::Cut
            };
            assert_eq!(child.state, expected);
        }
    }
}
