mod cli_support;

use cli_support::{action, cut, run, temp_path};
use serde_json::json;
use std::{fs, path::Path};

fn child(store: &Path, id: &str, parent: Option<&str>, dependencies: &[&str]) -> (i32, serde_json::Value) {
    let mut args = vec!["cut", id, "--store", store.to_str().unwrap(), "--json", "--group", "lib",
        "--goal", "deliver", "--done-when", "verified", "--at", "2026-12-25T10:00:00Z", "--actor", "frey"];
    if let Some(parent) = parent { args.extend(["--parent", parent]); }
    for dependency in dependencies { args.extend(["--depends-on", dependency]); }
    run(&args)
}

fn feature(store: &Path, id: &str) -> (i32, serde_json::Value) {
    run(&["feature", id, "--store", store.to_str().unwrap(), "--json"])
}

fn close(store: &Path, id: &str, removal: &[&str]) {
    for (command, flags) in [
        ("join", vec!["--revision", "r1"]),
        ("zone-test-pass", vec!["--revision", "r1"]),
        ("push-verified", vec!["--pushed", "r1", "--remote", "r1"]),
        ("close", removal.to_vec()),
    ] {
        let result = action(store, command, id, &flags);
        assert_eq!(result.0, 0, "{command} {id}: {}", result.1);
    }
}

#[test]
fn feature_reports_recut_predecessor_and_explicit_links() {
    let store = temp_path();
    assert_eq!(cut(&store, "P").0, 0);
    assert_eq!(child(&store, "producer", Some("P"), &[]).0, 0);
    assert_eq!(child(&store, "P-b", Some("P"), &["producer"]).0, 0);
    assert_eq!(child(&store, "P-c", Some("P"), &[]).0, 0);
    close(&store, "P-b", &["--removed"]);
    let recut = action(&store, "cut", "P-b-01", &[
        "--group", "lib", "--goal", "deliver", "--done-when", "verified",
        "--parent", "P", "--depends-on", "producer", "--attempt-of", "P-b",
    ]);
    assert_eq!(recut.0, 0, "{}", recut.1);
    let (code, report) = feature(&store, "P");
    assert_eq!(code, 0, "{report}");
    assert_eq!(report["parent"], "P");
    let children = report["children"].as_array().unwrap();
    assert_eq!(children.iter().map(|item| item["id"].as_str().unwrap()).collect::<Vec<_>>(),
        vec!["P-b", "P-b-01", "P-c", "producer"]);
    for (id, predecessor, dependencies) in [
        ("P-b", json!(null), json!(["producer"])),
        ("P-b-01", json!("P-b"), json!(["producer"])),
        ("P-c", json!(null), json!([])),
        ("producer", json!(null), json!([])),
    ] {
        let child = children.iter().find(|item| item["id"] == id).unwrap();
        assert_eq!(child.get("attempt_of"), Some(&predecessor), "{id}: {child}");
        assert_eq!(child["dependencies"], dependencies, "{id}");
        assert_eq!(child["unmet_dependencies"], dependencies, "{id}");
    }
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn feature_reports_direct_children_and_readiness() {
    let store = temp_path();
    assert_eq!(cut(&store, "P").0, 0);
    assert_eq!(feature(&store, "P"), (0, json!({"ok":true,"parent":"P","children":[],"parent_ready":false})));
    for (id, deps) in [("A", vec![]), ("B", vec!["A"]), ("C", vec![]), ("D", vec!["B"])] {
        assert_eq!(child(&store, id, Some("P"), &deps).0, 0, "{id}");
    }
    assert_eq!(cut(&store, "Q").0, 0);
    assert_eq!(child(&store, "unrelated", Some("Q"), &[]).0, 0);
    for (closed, expected) in [
        (None, json!([["A"],["B"]])),
        (Some("A"), json!([[],["B"]])),
        (Some("C"), json!([[],["B"]])),
        (Some("B"), json!([[],[]])),
    ] {
        if let Some(id) = closed { close(&store, id, &["--removed"]); }
        let (code, answer) = feature(&store, "P");
        assert_eq!(code, 0, "{answer}");
        assert_eq!(answer["parent_ready"], false);
        let children = answer["children"].as_array().unwrap();
        assert_eq!(children.iter().map(|c| c["id"].as_str().unwrap()).collect::<Vec<_>>(), vec!["A", "B", "C", "D"]);
        assert_eq!(children[1]["dependencies"], json!(["A"]));
        assert_eq!(children[3]["dependencies"], json!(["B"]));
        assert_eq!(json!([children[1]["unmet_dependencies"], children[3]["unmet_dependencies"]]), expected);
    }
    close(&store, "D", &["--clean-failed", "busy"]);
    let result = feature(&store, "P");
    assert_eq!(result.0, 0);
    assert_eq!(result.1["parent_ready"], true);
    assert_eq!(result.1["children"][3]["cleanup_pending"], true);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn cut_validates_dependency_edges_without_writing() {
    let store = temp_path();
    for id in ["P", "Q"] { assert_eq!(cut(&store, id).0, 0); }
    assert_eq!(child(&store, "A", Some("P"), &[]).0, 0);
    assert_eq!(child(&store, "foreign", Some("Q"), &[]).0, 0);
    assert_eq!(child(&store, "legacy", Some("missing"), &[]).0, 0);
    for (id, parent, deps) in [
        ("no-parent", None, vec!["A"]), ("missing-parent", Some("missing"), vec!["A"]),
        ("duplicate", Some("P"), vec!["A", "A"]), ("self", Some("P"), vec!["self"]),
        ("other-parent", Some("P"), vec!["foreign"]), ("unknown", Some("P"), vec!["absent"]),
    ] {
        let result = child(&store, id, parent, &deps);
        assert_eq!(result.0, 3, "{id}: {}", result.1);
        assert_eq!(result.1["rule"], "bad-dependency", "{id}");
        assert!(!store.join(format!("{id}.json")).exists());
    }
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn feature_fails_closed_on_torn_records_and_keeps_list_permissive() {
    let store = temp_path();
    assert_eq!(cut(&store, "P").0, 0);
    assert_eq!(child(&store, "A", Some("P"), &[]).0, 0);
    assert_eq!(feature(&store, "missing").0, 4);
    assert_eq!(feature(&store, "bad/id").1["rule"], "bad-id");
    fs::write(store.join("A.json"), b"{").unwrap();
    assert_eq!(feature(&store, "P").0, 5);
    assert_eq!(child(&store, "B", Some("P"), &["A"]).0, 5);
    assert!(!store.join("B.json").exists());
    assert_eq!(run(&["list", "--store", store.to_str().unwrap(), "--json"]).0, 0);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn cleanup_pending_resolves_once_without_losing_history() {
    let store = temp_path();
    assert_eq!(cut(&store, "P").0, 0);
    assert_eq!(child(&store, "A", Some("P"), &[]).0, 0);
    close(&store, "A", &["--clean-failed", "busy"]);
    let pending = || run(&["cleanup-pending", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(pending(), (0, json!({"ok":true,"pending":[{"id":"A","group":"lib","error":"busy"}]})));
    assert_eq!(action(&store, "close", "A", &["--removed"]).0, 0);
    assert_eq!(pending().1["pending"].as_array().unwrap().len(), 1);
    let before = run(&["show", "A", "--store", store.to_str().unwrap(), "--json"]).1;
    let resolved = action(&store, "cleanup-resolved", "A", &["--evidence", "cleared"]);
    assert_eq!(resolved.0, 0, "{}", resolved.1);
    assert_eq!(pending(), (0, json!({"ok":true,"pending":[]})));
    let after = run(&["show", "A", "--store", store.to_str().unwrap(), "--json"]).1;
    let history = after["record"]["history"].as_array().unwrap();
    let prior = before["record"]["history"].as_array().unwrap();
    assert_eq!(history.len(), prior.len() + 1);
    assert_eq!(&history[..prior.len()], prior.as_slice());
    let bytes = fs::read(store.join("A.json")).unwrap();
    assert_eq!(action(&store, "cleanup-resolved", "A", &["--evidence", "cleared"]).0, 0);
    assert_eq!(fs::read(store.join("A.json")).unwrap(), bytes);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn add_dependency_records_and_replays_without_recut() {
    for terminal in ["open", "closed", "withdrawn"] {
        let store = temp_path();
        assert_eq!(cut(&store, "P").0, 0);
        for id in ["A", "B", "C"] {
            assert_eq!(child(&store, id, Some("P"), &[]).0, 0);
        }
        assert_eq!(action(&store, "join", "B", &["--revision", "r1", "--evidence", "prior"]).0, 0);
        assert_eq!(run(&["result", "B", "--result-id", "z1", "--name", "zone-test", "--outcome", "pass",
            "--revision", "r1", "--scope", "lib", "--at", "2026-12-25T10:00:00Z", "--actor", "dan",
            "--store", store.to_str().unwrap(), "--json"]).0, 0);
        let before = run(&["show", "B", "--store", store.to_str().unwrap(), "--json"]).1["record"].clone();
        let added = action(&store, "add-dependency", "B", &["--depends-on", "A", "--evidence", "edge-evidence"]);
        assert_eq!(added.0, 0, "{terminal}: {}", added.1);
        assert_eq!(added.1["ok"], true);
        let mut record = added.1["record"].clone();
        assert_eq!(record["dependencies"], json!(["A"]));
        let history = record["history"].as_array().unwrap();
        let prior = before["history"].as_array().unwrap();
        assert_eq!(history.len(), prior.len() + 1);
        assert_eq!(&history[..prior.len()], prior.as_slice());
        assert_eq!(history.last().unwrap()["at"], "2026-12-25T10:00:00Z");
        assert_eq!(history.last().unwrap()["actor"], "frey");
        assert_eq!(history.last().unwrap()["evidence"], json!(["edge-evidence"]));
        record["history"] = before["history"].clone();
        record.as_object_mut().unwrap().remove("dependencies");
        assert_eq!(record, before);
        assert_eq!(run(&["show", "B", "--store", store.to_str().unwrap(), "--json"]), added);
        let report = feature(&store, "P");
        assert_eq!(report.0, 0);
        assert_eq!(report.1["children"][1]["unmet_dependencies"], json!(["A"]));
        match terminal {
            "closed" => {
                assert_eq!(action(&store, "zone-test-pass", "B", &["--revision", "r1"]).0, 0);
                assert_eq!(action(&store, "push-verified", "B", &["--pushed", "r1", "--remote", "r1"]).0, 0);
                assert_eq!(action(&store, "close", "B", &["--removed"]).0, 0);
            }
            "withdrawn" => assert_eq!(action(&store, "withdraw", "B", &["--reason", "cancelled"]).0, 0),
            _ => (),
        }
        let saved = run(&["show", "B", "--store", store.to_str().unwrap(), "--json"]);
        let bytes = fs::read(store.join("B.json")).unwrap();
        let repeated = action(&store, "add-dependency", "B", &["--depends-on", "A", "--evidence", "different"]);
        assert_eq!(repeated, saved, "{terminal}");
        assert_eq!(fs::read(store.join("B.json")).unwrap(), bytes);
        if terminal != "open" {
            let refused = action(&store, "add-dependency", "B", &["--depends-on", "C"]);
            assert_eq!(refused.0, 3, "{terminal}: {}", refused.1);
            assert_eq!(refused.1["rule"], "transition-not-allowed");
            assert_eq!(fs::read(store.join("B.json")).unwrap(), bytes);
        }
        fs::remove_dir_all(store).unwrap();
    }
}

#[test]
fn add_dependency_refuses_invalid_edges_without_writes() {
    for (consumer, producer, code, key, error) in [
        ("missing", "A", 4, "error", "not-found"),
        ("B", "foreign", 3, "rule", "bad-dependency"),
        ("B", "absent", 3, "rule", "bad-dependency"),
        ("B", "B", 3, "rule", "bad-dependency"),
        ("A", "B", 3, "rule", "bad-dependency"),
        ("A", "C", 3, "rule", "bad-dependency"),
    ] {
        let store = temp_path();
        for id in ["P", "Q"] { assert_eq!(cut(&store, id).0, 0); }
        for (id, parent, deps) in [("A", "P", vec![]), ("B", "P", vec!["A"]),
            ("C", "P", vec!["B"]), ("foreign", "Q", vec![])] {
            assert_eq!(child(&store, id, Some(parent), &deps).0, 0);
        }
        let before: Vec<_> = ["P", "Q", "A", "B", "C", "foreign"].iter()
            .map(|id| fs::read(store.join(format!("{id}.json"))).unwrap()).collect();
        let result = action(&store, "add-dependency", consumer, &["--depends-on", producer]);
        assert_eq!(result.0, code, "{consumer} {producer}: {}", result.1);
        assert_eq!(result.1[key], error);
        let after: Vec<_> = ["P", "Q", "A", "B", "C", "foreign"].iter()
            .map(|id| fs::read(store.join(format!("{id}.json"))).unwrap()).collect();
        assert_eq!(after, before, "{consumer} {producer}");
        assert!(!store.join("missing.json").exists());
        fs::remove_dir_all(store).unwrap();
    }
}

#[test]
fn evaluate_order_uses_caller_supplied_producer_revision_keys() {
    let store = temp_path();
    let policy = temp_path();
    fs::write(&policy, r#"{"transitions":{"integration":{"default":["combined-test"]}}}"#).unwrap();
    assert_eq!(cut(&store, "P").0, 0);
    assert_eq!(child(&store, "A", Some("P"), &[]).0, 0);
    assert_eq!(child(&store, "B", Some("P"), &[]).0, 0);
    assert_eq!(action(&store, "add-dependency", "B", &["--depends-on", "A"]).0, 0);
    let result = run(&["result", "B", "--result-id", "c1", "--name", "combined-test", "--outcome", "pass",
        "--revision", "B:r1 A:r1", "--scope", "lib", "--at", "2026-12-25T10:00:00Z", "--actor", "dan",
        "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(result.0, 0, "{}", result.1);
    let before = fs::read(store.join("B.json")).unwrap();
    for (key, eligible, status, deciding) in [
        ("combined-test=B:r1 A:r1", true, "pass", json!("c1")),
        ("combined-test=B:r1 A:r2", false, "stale", serde_json::Value::Null),
    ] {
        let (code, answer) = run(&["evaluate", "--transition", "integration", "--parent", "develop-1.0",
            "--revision", "B:r1", "--revision-of", key, "--scope", "lib", "--policy", policy.to_str().unwrap(),
            "--order", "B", "--store", store.to_str().unwrap(), "--json"]);
        assert_eq!(code, 0, "{key}: {answer}");
        assert_eq!(answer["ok"], true);
        assert_eq!(answer["state"], "cut");
        assert_eq!(answer["eligible"], eligible);
        assert_eq!(answer["requirements"][0]["alternatives"][0]["revision"], &key["combined-test=".len()..]);
        assert_eq!(answer["requirements"][0]["alternatives"][0]["status"], status);
        assert_eq!(answer["requirements"][0]["alternatives"][0]["result"], deciding);
        assert_eq!(fs::read(store.join("B.json")).unwrap(), before);
    }
    fs::remove_file(policy).unwrap();
    fs::remove_dir_all(store).unwrap();
}
