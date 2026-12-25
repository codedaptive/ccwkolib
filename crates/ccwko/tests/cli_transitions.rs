mod cli_support;

use cli_support::{action, cut, run, temp_path};
use serde_json::json;
use std::fs;
use std::process::Command;
use std::path::Path;

fn name_pair(store: &Path, other: &str) -> (i32, serde_json::Value) {
    run(&["set-name", "pair", "--store", store.to_str().unwrap(), "--json", "--member", "app/app-1", "--member", other, "--at", "2026-12-25T10:00:00Z"])
}

fn cut_pair(store: &Path) {
    let path = store.to_str().unwrap();
    for (id, group, partner) in [
        ("app-1", "app", r#"{"group":"web","work_order":"web-1","observed_revision":"w1"}"#),
        ("web-1", "web", r#"{"group":"app","work_order":"app-1","observed_revision":"a1"}"#),
    ] {
        let (code, answer) = run(&["cut", id, "--store", path, "--json", "--group", group, "--goal", "deliver", "--done-when", "verified", "--partner", partner, "--at", "2026-12-25T10:00:00Z", "--actor", "frey"]);
        assert_eq!(code, 0, "{answer}");
    }
}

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

#[test]
fn set_name_returns_set() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = name_pair(&store, "web/web-1");
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer, json!({"ok":true,"set":{"name":"pair","members":[{"group":"app","work_order":"app-1","released_at":null},{"group":"web","work_order":"web-1","released_at":null}],"named_at":"2026-12-25T10:00:00Z","squashed":{},"ended_at":null}}));
    assert!(store.join("sets/pair.json").is_file());
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn naming_over_open_set_refused() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    assert_eq!(name_pair(&store, "web/web-1").0, 0);
    let path = store.join("sets/pair.json");
    let before = fs::read(&path).unwrap();
    let (code, answer) = name_pair(&store, "web/web-1");
    assert_eq!(code, 3, "{answer}");
    assert_eq!(answer["rule"], "set-open");
    assert_eq!(fs::read(path).unwrap(), before);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn set_name_rejects_small_and_malformed_members() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    for (flags, expected, key, value) in [
        (vec!["--member", "app/app-1"], 3, "rule", "set-too-small"),
        (vec!["--member", "invalid"], 2, "error", "usage"),
        (vec!["--actor", "frey"], 2, "error", "usage"),
    ] {
        let mut args = vec!["set-name", "pair", "--store", store.to_str().unwrap(), "--json", "--at", "2026-12-25T10:00:00Z"];
        args.extend(flags.clone());
        let (code, answer) = run(&args);
        assert_eq!(code, expected, "{flags:?}: {answer}");
        assert_eq!(answer[key], value, "{flags:?}");
    }
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn set_end_on_ended_set_changes_nothing() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    assert_eq!(name_pair(&store, "web/web-1").0, 0);
    let path = store.to_str().unwrap();
    let (code, answer) = run(&["set-end", "pair", "--store", path, "--json", "--at", "2026-12-25T11:00:00Z"]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer, json!({"ok":true,"set":{"name":"pair","members":[{"group":"app","work_order":"app-1","released_at":"2026-12-25T11:00:00Z"},{"group":"web","work_order":"web-1","released_at":"2026-12-25T11:00:00Z"}],"named_at":"2026-12-25T10:00:00Z","squashed":{},"ended_at":"2026-12-25T11:00:00Z"}}));
    let bytes = fs::read(store.join("sets/pair.json")).unwrap();
    let repeated = run(&["set-end", "pair", "--store", path, "--json", "--at", "2026-12-25T12:00:00Z"]);
    assert_eq!(repeated, (0, answer));
    assert_eq!(fs::read(store.join("sets/pair.json")).unwrap(), bytes);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn join_records_named_set() {
    let store = temp_path();
    cut_pair(&store);
    assert_eq!(name_pair(&store, "web/web-1").0, 0);
    let (code, answer) = action(&store, "join", "app-1", &["--revision", "r1", "--set", "pair"]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["record"]["history"].as_array().unwrap().last().unwrap()["event"], json!({"step":{"join":{"revision":"r1","set":"pair"}}}));
    fs::remove_dir_all(store).unwrap();
}

fn assert_join_refused(store: &Path, flags: &[&str], rule: &str) {
    let path = store.join("app-1.json");
    let before = fs::read(&path).unwrap();
    let (code, answer) = action(store, "join", "app-1", flags);
    assert_eq!(code, 3, "{flags:?}: {answer}");
    assert_eq!(answer["rule"], rule, "{flags:?}");
    assert_eq!(fs::read(path).unwrap(), before, "{flags:?}");
}

#[test]
fn join_refuses_ended_set() {
    let store = temp_path();
    cut_pair(&store);
    assert_eq!(name_pair(&store, "web/web-1").0, 0);
    assert_eq!(run(&["set-end", "pair", "--store", store.to_str().unwrap(), "--at", "2026-12-25T11:00:00Z"]).0, 0);
    assert_join_refused(&store, &["--revision", "r1", "--set", "pair"], "set-ended");
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn join_refuses_changed_members() {
    for (other, flags) in [
        ("db/db-1", vec!["--revision", "r1", "--set", "pair"]),
        ("web/web-1", vec!["--revision", "r1"]),
    ] {
        let store = temp_path();
        cut_pair(&store);
        assert_eq!(name_pair(&store, other).0, 0, "{other}");
        assert_join_refused(&store, &flags, "set-mismatch");
        fs::remove_dir_all(store).unwrap();
    }
}

#[test]
fn repeat_close_returns_unchanged_record() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    for (command, flags) in [
        ("join", vec!["--revision", "r1"]),
        ("zone-test-pass", vec!["--revision", "r1"]),
        ("push-verified", vec!["--pushed", "r1", "--remote", "r1"]),
    ] {
        assert_eq!(action(&store, command, "order", &flags).0, 0);
    }
    let first = action(&store, "close", "order", &["--removed"]);
    assert_eq!(first.0, 0);
    let bytes = fs::read(store.join("order.json")).unwrap();
    let second = action(&store, "close", "order", &["--kept", "file"]);
    assert_eq!(second.0, 0, "{}", second.1);
    assert_eq!(second.1["record"], first.1["record"]);
    assert_eq!(fs::read(store.join("order.json")).unwrap(), bytes);
    fs::remove_dir_all(store).unwrap();
}
