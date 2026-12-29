use ccwkolib::{NeedEntry, State, WorkOrder};
use serde_json::Value;
use super::strings;

pub fn scope_record(value: &Value) -> WorkOrder {
    WorkOrder {
        id: value["id"].as_str().unwrap_or("fixture").into(),
        group: value["group"].as_str().unwrap_or("fixture").into(),
        parent: value["parent"].as_str().map(str::to_owned), dependencies: strings(&value["dependencies"]), attempt_of: None,
        goal: "fixture goal".into(), done_when: "fixture done".into(),
        declared_paths: strings(&value["declared_paths"]),
        needs: strings(&value["needed_paths"]).into_iter().map(|path| NeedEntry {
            at: "2025-12-02T00:00:00Z".into(), path, actor: "fixture".into(),
        }).collect(),
        partners: vec![], folder: value["folder"].as_str().map(str::to_owned),
        state: State::Cut, history: vec![], evidence: vec![], results: vec![],
    }
}
