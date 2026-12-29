#![cfg(feature = "validation")]

mod cli_support;

use ccwkolib::{FileStore, HistoryEntry, HistoryEvent, Priority, State, Store, WorkOrder};
use cli_support::temp_path;
use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn validation_list_latency() {
    let folder = temp_path();
    let mut store = FileStore::open(&folder).unwrap();
    store.create_if_missing().unwrap();
    for number in 0..500 {
        store.write(&WorkOrder {
            id: format!("order-{number:03}"),
            group: "lib".into(),
            parent: None,
            dependencies: vec![],
            attempt_of: None,
            goal: "deliver".into(),
            done_when: "verified".into(),
            declared_paths: vec!["src".into()],
            needs: vec![],
            partners: vec![],
            folder: None,
            state: State::Cut,
            history: vec![HistoryEntry {
                at: "2026-12-25T10:00:00Z".into(),
                actor: "frey".into(),
                event: HistoryEvent::Cut,
                priority: Priority::Routine,
                evidence: vec![],
            }],
            evidence: vec![],
            results: vec![],
        }).unwrap();
    }
    let start = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_ccwko"))
        .args(["list", "--store", folder.to_str().unwrap(), "--json"])
        .output().unwrap();
    let elapsed = start.elapsed();
    assert_eq!(output.status.code(), Some(0));
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["orders"].as_array().unwrap().len(), 500);
    assert!(elapsed < Duration::from_millis(250), "list took {elapsed:?}");
    fs::remove_dir_all(folder).unwrap();
}
