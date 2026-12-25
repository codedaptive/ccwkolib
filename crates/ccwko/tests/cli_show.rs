mod cli_support;

use cli_support::{cut, run, temp_path};
use std::fs;

#[test]
fn show_unknown_id_refused() {
    let store = temp_path();
    fs::create_dir(&store).unwrap();
    let (code, answer) = run(&["show", "missing", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 4);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["error"], "not-found");
    assert!(answer["reason"].as_str().unwrap().contains("missing"));
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn show_bad_id_refused() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = run(&["show", "a/b", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 3);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["rule"], "bad-id");
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn show_returns_the_record() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = run(&["show", "order", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["record"]["id"], "order");
    assert_eq!(answer["record"]["group"], "lib");
    assert_eq!(answer["record"]["state"], "cut");
    assert_eq!(answer["record"]["history"][0]["event"], "cut");
    fs::remove_dir_all(store).unwrap();
}
