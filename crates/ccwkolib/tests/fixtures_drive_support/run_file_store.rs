use super::{assert_record, scope_record, text};
use ccwkolib::{
    ledger_apply, Answer, FileStore, Ledger, Removal, Report, State, Step, Store, StoreError,
    StoreErrorKind,
};
use serde_json::{json, Value};
use std::fs::{self, File, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

struct FixtureFolder(PathBuf);

impl Drop for FixtureFolder {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, Permissions::from_mode(0o700)).unwrap();
        fs::remove_dir_all(&self.0).unwrap();
    }
}

pub fn run_file_store(input: &Value, expected: &Value, report: Report) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!("ccwkolib-fixture-{}-{}",
        std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&path).unwrap();
    let folder = FixtureFolder(path);
    let mut store = FileStore::open(&folder.0).unwrap();
    match input["operation"].as_str().unwrap() {
        "list" => list(&mut store, &folder.0, input, expected),
        "write_record" => write(&mut store, &folder.0, input, expected),
        "close" => close(store, &folder.0, input, expected, report),
        "read_record" => {
            let path = folder.0.join("fixture.json");
            if input.get("store_failure").is_some() {
                fs::create_dir(path).unwrap();
            } else {
                fs::write(path, text(&input["content"])).unwrap();
            }
            assert_store_fault(&store.read("fixture").unwrap_err(), expected);
        }
        other => panic!("unknown file operation: {other}"),
    }
}

fn assert_store_fault(fault: &StoreError, expected: &Value) {
    let error = &expected["error"];
    let failed_save = expected.get("stored_bytes_unchanged").is_some();
    let kind = match error.get("kind") {
        Some(kind) if kind == "access_error" => StoreErrorKind::Access,
        Some(kind) if kind == "malformed_record" => StoreErrorKind::Torn,
        None if failed_save => StoreErrorKind::Access,
        other => panic!("unexpected fixture store error kind: {other:?}"),
    };
    assert_eq!(fault.kind, kind);
    let Some(reasons) = error.get("reason_contains") else { return };
    for reason in reasons.as_array().unwrap() {
        if failed_save && reason == "disk full" { continue; }
        assert!(fault.reason.contains(reason.as_str().unwrap()),
            "store reason {:?} does not contain {reason}", fault.reason);
    }
}

fn list(store: &mut FileStore, folder: &Path, input: &Value, expected: &Value) {
    for item in input["store"].as_array().unwrap() {
        let path = folder.join(format!("{}.json", text(&item["id"])));
        let Some(content) = item["content"].as_str() else {
            assert_eq!(item["listed"], true);
            symlink("vanished-target", path).unwrap();
            continue;
        };
        match serde_json::from_str::<Value>(content) {
            Ok(record) => store.write(&scope_record(&record)).unwrap(),
            Err(_) => fs::write(path, content).unwrap(),
        }
    }
    let records = store.read_all().unwrap().into_iter()
        .map(|order| json!({"id": order.id})).collect::<Vec<_>>();
    assert_eq!(Value::Array(records), expected["result"]);
}

fn write(store: &mut FileStore, folder: &Path, input: &Value, expected: &Value) {
    let mut order = scope_record(input);
    store.write(&order).unwrap();
    let path = folder.join(format!("{}.json", order.id));
    let old_reader = File::open(&path).unwrap();
    let prior: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    order.evidence.push(input["record"].to_string());
    store.write(&order).unwrap();
    assert_eq!(serde_json::from_reader::<_, Value>(old_reader).unwrap(), prior);
    let reopened = FileStore::open(folder).unwrap();
    let saved = reopened.read(&order.id).unwrap().unwrap();
    assert_eq!(saved == order, expected["result"]["whole_document"]);
    assert_eq!(serde_json::from_str::<Value>(&saved.evidence[0]).unwrap(), expected["read_back"]);
}

fn close(mut store: FileStore, folder: &Path, input: &Value, expected: &Value, report: Report) {
    let mut order = scope_record(&input["record"]);
    let path = folder.join(format!("{}.json", order.id));
    if let Some(payload) = input.get("closed_record_bytes") {
        order.state = State::Closed;
        order.evidence.push(text(payload));
        store.write(&order).unwrap();
    } else if input["open_record_exists"] == false {
        fs::set_permissions(folder, Permissions::from_mode(0o000)).unwrap();
    } else {
        order.state = State::Pushed;
        store.write(&order).unwrap();
        fs::set_permissions(folder, Permissions::from_mode(0o555)).unwrap();
    }
    let before = fs::read(&path).ok();
    let mut ledger = Ledger::Enabled(store);
    let step = Step::Close { removal: Removal::Removed };
    let answer = ledger_apply(&mut ledger, &order.id, step, report);
    if expected.get("error").is_some() {
        let Answer::StoreFailed(fault) = answer else { panic!("expected store fault, got {answer:?}") };
        assert_store_fault(&fault, expected);
        if let Some(unchanged) = expected.get("stored_bytes_unchanged") {
            assert_eq!(fs::read(&path).unwrap() == before.unwrap(), *unchanged);
        }
        return;
    }
    let Answer::Refused(refusal) = answer else { panic!("expected refusal, got {answer:?}") };
    assert_eq!(refusal.rule, "transition-not-allowed");
    assert_eq!(fs::read(path).unwrap(), before.unwrap());
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    let saved = store.read(&order.id).unwrap().unwrap();
    assert_eq!(saved.evidence[0], expected["closed_record_bytes"]);
    assert_record(&saved, &expected["record"]);
}
