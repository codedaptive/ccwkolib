mod cli_support;

use cli_support::{action, cut, run, temp_path};
use serde_json::json;
use std::fs;
use std::process::Command;

#[test]
fn refused_transition_exits_nonzero_with_rule() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = action(&store, "push-verified", "order", &["--pushed", "rev", "--remote", "rev"]);
    assert_eq!(code, 3);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["rule"], "transition-not-allowed");
    assert!(answer["reason"].is_string());
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn refused_transition_leaves_record() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let path = store.join("order.json");
    let before = fs::read(&path).unwrap();
    let shown = run(&["show", "order", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(shown.0, 0);
    assert_eq!(action(&store, "push-verified", "order", &["--pushed", "rev", "--remote", "rev"]).0, 3);
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(run(&["show", "order", "--store", store.to_str().unwrap(), "--json"]), shown);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn join_records_event_without_vcs() {
    let store = temp_path();
    let cwd = temp_path();
    let empty_path = temp_path();
    fs::create_dir(&cwd).unwrap();
    fs::create_dir(&empty_path).unwrap();
    assert_eq!(cut(&store, "order").0, 0);
    let output = Command::new(env!("CARGO_BIN_EXE_ccwko"))
        .current_dir(&cwd).env("PATH", &empty_path)
        .args(["join", "order", "--store", store.to_str().unwrap(), "--json", "--revision", "rev-a", "--at", "2026-12-25T10:00:00Z", "--actor", "frey"])
        .output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["record"]["state"], "joined");
    assert_eq!(answer["record"]["history"].as_array().unwrap().last().unwrap()["event"], json!({"step":{"join":{"revision":"rev-a","set":null}}}));
    for folder in [&store, &cwd] {
        assert!(!folder.join(".git").exists());
        assert!(!folder.join(".jj").exists());
    }
    fs::remove_dir_all(store).unwrap();
    fs::remove_dir_all(cwd).unwrap();
    fs::remove_dir_all(empty_path).unwrap();
}

#[test]
fn each_transition_answers_with_its_record() {
    let store = temp_path();
    let cut_answer = cut(&store, "main");
    assert_eq!(cut_answer.0, 0);
    assert_eq!(cut_answer.1["ok"], true);
    assert_eq!(cut_answer.1["record"]["state"], "cut");
    assert_eq!(cut_answer.1["record"]["history"][0]["event"], "cut");
    for id in ["withdrawn", "kept", "failed", "needed"] {
        assert_eq!(cut(&store, id).0, 0);
    }
    let cases: Vec<(&str, &str, Vec<&str>, &str, serde_json::Value)> = vec![
        ("join", "main", vec!["--revision", "rev"], "joined", json!({"step":{"join":{"revision":"rev","set":null}}})),
        ("zone-test-pass", "main", vec!["--revision", "rev", "--outcome", "passed"], "zone_tested", json!({"step":{"zone_test_pass":{"revision":"rev","outcome":"passed"}}})),
        ("push-verified", "main", vec!["--pushed", "rev", "--remote", "rev"], "pushed", json!({"step":{"push_verified":{"pushed":"rev","remote":"rev"}}})),
        ("close", "main", vec!["--removed"], "closed", json!({"step":{"close":{"removal":"removed"}}})),
        ("withdraw", "withdrawn", vec!["--reason", "cancelled"], "withdrawn", json!({"step":{"withdraw":{"reason":"cancelled"}}})),
        ("need", "needed", vec!["--path", "docs"], "cut", json!("cut")),
        ("join", "kept", vec!["--revision", "rev"], "joined", json!({"step":{"join":{"revision":"rev","set":null}}})),
        ("zone-test-pass", "kept", vec!["--revision", "rev"], "zone_tested", json!({"step":{"zone_test_pass":{"revision":"rev","outcome":"passed"}}})),
        ("push-verified", "kept", vec!["--pushed", "rev", "--remote", "rev"], "pushed", json!({"step":{"push_verified":{"pushed":"rev","remote":"rev"}}})),
        ("close", "kept", vec!["--kept", "file-a", "--kept", "file-b"], "closed", json!({"step":{"close":{"removal":{"kept":["file-a","file-b"]}}}})),
        ("join", "failed", vec!["--revision", "rev"], "joined", json!({"step":{"join":{"revision":"rev","set":null}}})),
        ("zone-test-pass", "failed", vec!["--revision", "rev"], "zone_tested", json!({"step":{"zone_test_pass":{"revision":"rev","outcome":"passed"}}})),
        ("push-verified", "failed", vec!["--pushed", "rev", "--remote", "rev"], "pushed", json!({"step":{"push_verified":{"pushed":"rev","remote":"rev"}}})),
        ("close", "failed", vec!["--clean-failed", "busy"], "closed", json!({"step":{"close":{"removal":{"failed":{"error":"busy"}}}}})),
    ];
    for (command, id, flags, state, event) in cases {
        let (code, answer) = action(&store, command, id, &flags);
        assert_eq!(code, 0, "{command} {id}: {answer}");
        assert_eq!(answer["ok"], true, "{command} {id}");
        assert_eq!(answer["record"]["state"], state, "{command} {id}");
        assert_eq!(answer["record"]["history"].as_array().unwrap().last().unwrap()["event"], event, "{command} {id}");
        if command == "need" {
            assert_eq!(answer["record"]["needs"], json!([{"at":"2026-12-25T10:00:00Z","path":"docs","actor":"frey"}]));
        }
    }
    fs::remove_dir_all(store).unwrap();
}
