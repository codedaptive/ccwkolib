use super::{assert_record, lifecycle_record, run_file_store, scope_record, strings, text};
use ccwkolib::{
    ledger_apply, ledger_cut, ledger_list, Answer, CutRequest, Ledger, MemoryRecord, MemoryStore,
    Removal, Report, State, Step, Store, StoreErrorKind, WorkOrder,
};
use serde_json::{json, Value};

pub fn run_store(case: &Value) {
    let input = &case["input"];
    let expected = &case["expected"];
    if matches!(input["operation"].as_str(), Some("zone_set" | "set-end")) ||
        (input["operation"] == "join" && (input.get("initial_set").is_some() || input.get("set").is_some())) {
        return super::run_sets::run_sets(case);
    }
    let report = Report {
        at: input["time"].as_str().unwrap_or("2026-01-01T00:00:00Z").into(),
        actor: input["actor"].as_str().unwrap_or("fixture").into(),
        evidence: input["join_outcome"]["warning"].as_str().map(String::from).into_iter().collect(),
    };
    if input.get("store_failure").is_some() || input.get("closed_record_bytes").is_some() ||
        input.get("content").is_some() || input["operation"] == "write_record" || lists_file_content(input) {
        return run_file_store(input, expected, report);
    }
    let mut store = MemoryStore::default();
    match input["operation"].as_str().unwrap() {
        "list" => list_case(input, expected),
        "cut" => cut_case(input, expected, report),
        "join" | "close" => transition(input, expected, report),
        "read_record" => {
            if input["stored"].is_null() {
                assert_eq!(store.read("fixture"), Ok(None));
            } else {
                let mut order = scope_record(&input["stored"]);
                order.id = "fixture".into();
                store.write(&order).unwrap();
                assert_eq!(store.read("fixture").unwrap(), Some(order));
            }
        },
        other => panic!("unknown memory operation: {other}"),
    }
}

fn lists_file_content(input: &Value) -> bool {
    input["operation"] == "list" &&
        input["store"].as_array().unwrap().iter().any(|item| item.get("content").is_some())
}

fn list_case(input: &Value, expected: &Value) {
    let mut store = MemoryStore::default();
    for item in input["store"].as_array().unwrap() {
        let mut order = scope_record(item);
        if item["state"] == "closed" { order.state = State::Closed; }
        store.write(&order).unwrap();
    }
    let answer = ledger_list(&Ledger::Enabled(store));
    let Answer::Done(listed) = answer else { panic!("expected a list, got {answer:?}") };
    let ids: Vec<Value> = listed.iter().map(|open| json!({"id": open.order.id})).collect();
    assert_eq!(Value::Array(ids), expected["result"]);
}

fn cut_over_torn_record(input: &Value, expected: &Value, report: Report) {
    let id = input["id"].as_str().unwrap();
    let mut store = MemoryStore::default();
    store.records.insert(id.into(), MemoryRecord::Bytes(text(&input["stored_bytes"]).into_bytes()));
    let request = CutRequest {
        id: id.into(), group: text(&input["group"]),
        goal: Some("fixture goal".into()), done_when: Some("fixture done".into()),
        declared_paths: vec![], folder: None, parent: None, dependencies: vec![], attempt_of: None, partners: None,
    };
    let mut ledger = Ledger::Enabled(store);
    let answer = ledger_cut(&mut ledger, request, report);
    let Answer::StoreFailed(fault) = answer else { panic!("expected store fault, got {answer:?}") };
    assert_eq!(fault.kind, StoreErrorKind::Torn);
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.records[id], MemoryRecord::Bytes(text(&expected["stored_bytes"]).into_bytes()));
}

fn cut_case(input: &Value, expected: &Value, report: Report) {
    if input.get("stored_bytes").is_some() {
        return cut_over_torn_record(input, expected, report);
    }
    let mut store = MemoryStore::default();
    let stored = input.get("stored").unwrap_or(&input["prior"]);
    if stored.is_object() {
        let mut prior = stored.clone();
        if prior.get("state").is_none() { prior["state"] = "cut".into(); }
        if prior.get("done_when").is_none() { prior["done_when"] = "".into(); }
        store.write(&lifecycle_record(&prior)).unwrap();
    }
    let id = input["id"].as_str().unwrap();
    let request = CutRequest {
        id: id.into(), group: text(input.get("group").unwrap_or(&stored["group"])),
        goal: input.get("goal").unwrap_or(&stored["goal"]).as_str().map(String::from),
        done_when: input.get("done_when").unwrap_or(&stored["done_when"]).as_str().map(String::from),
        declared_paths: strings(&input["declared_paths"]), folder: Some(format!("folder-{id}")),
        parent: None, dependencies: vec![], attempt_of: None, partners: None,
    };
    let before = store.records.clone();
    let mut ledger = Ledger::Enabled(store);
    let answer = ledger_cut(&mut ledger, request, report);
    if expected.get("refused").is_none() {
        return check_saved(ledger, answer, id, expected);
    }
    let Answer::Refused(refusal) = answer else { panic!("expected refusal, got {answer:?}") };
    assert_eq!(refusal.rule, if input.get("prior").is_some() { "missing-goal-or-done" } else { "record-exists" });
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.records, before);
    if let Some(record) = expected.get("record") {
        assert_record(&store.read(id).unwrap().unwrap(), record);
    }
}

fn transition(input: &Value, expected: &Value, report: Report) {
    let mut order = scope_record(&input["record"]);
    let step = if input["operation"] == "join" {
        order = lifecycle_record(&input["record"]);
        assert_eq!(input["join_outcome"]["status"], "joined");
        Step::Join { revision: "fixture".into(), set: None }
    } else {
        order.state = State::Pushed;
        Step::Close { removal: input["folder_outcome"].get("kept")
            .map_or(Removal::Removed, |entries| Removal::Kept(strings(entries))) }
    };
    let mut store = MemoryStore::default();
    store.write(&order).unwrap();
    let mut ledger = Ledger::Enabled(store);
    let answer = ledger_apply(&mut ledger, &order.id, step, report);
    check_saved(ledger, answer, &order.id, expected);
}

fn check_saved(ledger: Ledger<MemoryStore>, answer: Answer<WorkOrder>, id: &str, expected: &Value) {
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    let saved = store.read(id).unwrap().unwrap();
    assert_record(&saved, &expected["record"]);
    assert_eq!(answer, Answer::Done(saved));
}
