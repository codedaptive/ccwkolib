mod cli_support;

use cli_support::{action, cut, run, temp_path};
use serde_json::json;
use std::fs;

#[test]
fn fail_landing_recorded_and_listed_by_failures() {
    let store = temp_path();
    let path = store.to_str().unwrap();
    assert_eq!(cut(&store, "order").0, 0);
    assert_eq!(action(&store, "join", "order", &["--revision", "rev"]).0, 0);
    let (code, answer) = action(&store, "fail-landing", "order", &["--detail", "conflict"]);
    assert_eq!(code, 0);
    assert_eq!(answer["ok"], true);
    let last = answer["record"]["history"].as_array().unwrap().last().unwrap();
    assert_eq!(last["event"], json!({"failed_landing":{"detail":"conflict"}}));
    assert_eq!(last["priority"], "one");
    let (code, answer) = run(&["failures", "--store", path, "--json"]);
    assert_eq!(code, 0);
    assert_eq!(answer["orders"].as_array().unwrap().len(), 1);
    assert_eq!(answer["orders"][0]["id"], "order");
    assert_eq!(action(&store, "withdraw", "order", &["--reason", "cancelled"]).0, 0);
    let (code, answer) = run(&["failures", "--store", path, "--json"]);
    assert_eq!(code, 0);
    assert_eq!(answer["orders"], json!([]));
    fs::remove_dir_all(store).unwrap();
}
