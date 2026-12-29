mod cli_support;

use serde_json::json;
use std::fs;
use std::path::PathBuf;

struct Temporary(PathBuf);

impl Temporary {
    fn new() -> Self {
        Self(cli_support::temp_path())
    }

    fn text(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if self.0.is_dir() {
            fs::remove_dir_all(&self.0).unwrap();
        } else if self.0.exists() {
            fs::remove_file(&self.0).unwrap();
        }
    }
}

fn write_policy(path: &Temporary) {
    let policy = json!({
        "transitions": {
            "zone": {"default": ["zone-test"]},
            "integration": {
                "default": ["zone-test", "combined-test", "agent-review"],
                "parents": {"hotfix": ["zone-test", "agent-review"]}
            }
        },
        "reporters": {"agent-review": ["adams", "kong"]}
    });
    fs::write(&path.0, serde_json::to_vec(&policy).unwrap()).unwrap();
}

#[test]
fn result_repeat_returns_record_and_refuses_reordered_evidence() {
    let store = Temporary::new();
    let (exit, cut) = cli_support::cut(&store.0, "wo-1");
    assert_eq!(exit, 0, "{cut}");
    let args = [
        "result", "wo-1", "--result-id", "z1", "--name", "zone-test", "--outcome", "pass",
        "--revision", "r1", "--scope", "lib", "--at", "2026-12-26T10:00:00Z", "--actor", "dan",
        "--evidence", "a", "--evidence", "b", "--evidence", "a", "--store", store.text(), "--json",
    ];
    let (exit, first) = cli_support::run(&args);
    assert_eq!(exit, 0, "{first}");
    assert_eq!(first["record"]["results"].as_array().unwrap().len(), 1);
    let mut reordered = args;
    reordered[19] = "a";
    reordered[21] = "b";
    let (exit, refused) = cli_support::run(&reordered);
    assert_eq!(exit, 3, "{refused}");
    assert_eq!(refused["rule"], "result-exists");
    let (exit, after_refusal) = cli_support::run(&["show", "wo-1", "--store", store.text(), "--json"]);
    assert_eq!(exit, 0, "{after_refusal}");
    assert_eq!(after_refusal["record"], first["record"]);
    let (exit, replay) = cli_support::run(&args);
    assert_eq!(exit, 0, "{replay}");
    assert_eq!(replay["record"], first["record"]);
    let (exit, after_replay) = cli_support::run(&["show", "wo-1", "--store", store.text(), "--json"]);
    assert_eq!(exit, 0, "{after_replay}");
    assert_eq!(after_replay["record"], first["record"]);
}

#[test]
fn result_unknown_order_exits_4() {
    let store = Temporary::new();
    let (exit, cut) = cli_support::cut(&store.0, "known-order");
    assert_eq!(exit, 0, "{cut}");
    let (exit, answer) = cli_support::run(&[
        "result", "other-id", "--result-id", "z1", "--name", "zone-test", "--outcome", "pass",
        "--revision", "r1", "--scope", "lib", "--at", "2026-12-26T10:00:00Z", "--actor", "dan",
        "--evidence", "fixture-evidence", "--store", store.text(), "--json",
    ]);
    assert_eq!(exit, 4, "{answer}");
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["error"], "not-found");
}

#[test]
fn evaluate_unknown_order_exits_4() {
    let store = Temporary::new();
    let policy = Temporary::new();
    write_policy(&policy);
    let (exit, cut) = cli_support::cut(&store.0, "known-order");
    assert_eq!(exit, 0, "{cut}");
    let (exit, answer) = cli_support::run(&[
        "evaluate", "--transition", "zone", "--parent", "develop-1.0", "--revision", "r1",
        "--scope", "lib", "--policy", policy.text(), "--order", "other-id", "--store", store.text(), "--json",
    ]);
    assert_eq!(exit, 4, "{answer}");
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["error"], "not-found");
}

#[test]
fn evaluate_without_order_opens_no_store() {
    let store = Temporary::new();
    let policy = Temporary::new();
    let results = Temporary::new();
    write_policy(&policy);
    fs::write(&results.0, "[]").unwrap();
    for with_store in [true, false] {
        let mut args = vec![
            "evaluate", "--transition", "zone", "--parent", "develop-1.0", "--revision", "r1",
            "--scope", "lib", "--policy", policy.text(), "--results", results.text(), "--json",
        ];
        if with_store {
            args.extend(["--store", store.text()]);
        }
        let (exit, answer) = cli_support::run(&args);
        assert_eq!(exit, 0, "with_store={with_store}, {answer}");
        assert_eq!(answer["ok"], true);
        assert_eq!(answer["eligible"], false);
        assert!(answer.get("state").is_none());
        assert!(!store.0.exists());
    }
}
