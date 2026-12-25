mod cli_support;

use cli_support::{action, cut, run, temp_path};
use std::fs;

#[test]
fn read_of_missing_store_exits_5_and_creates_nothing() {
    let store = temp_path();
    let path = store.to_str().unwrap();
    for command in [vec!["show", "order"], vec!["list"], vec!["failures"]] {
        let mut args = command.clone();
        args.extend(["--store", path, "--json"]);
        let (code, answer) = run(&args);
        assert_eq!(code, 5, "{command:?}");
        assert_eq!(answer["ok"], false);
        assert_eq!(answer["error"], "access");
        assert!(answer["reason"].as_str().unwrap().contains(path));
        assert!(!store.exists());
    }
}

#[test]
fn transition_on_folder_without_lock_exits_5_and_creates_nothing() {
    let store = temp_path();
    fs::create_dir(&store).unwrap();
    let (code, answer) = action(&store, "join", "order", &["--revision", "rev"]);
    assert_eq!(code, 5);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["error"], "access");
    assert!(answer["reason"].as_str().unwrap().contains(store.to_str().unwrap()));
    assert_eq!(fs::read_dir(&store).unwrap().count(), 0);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn refused_cut_on_missing_store_exits_3_and_creates_nothing() {
    let store = temp_path();
    let at = "2026-12-25T10:00:00Z";
    for (id, time, goal, rule) in [
        ("order", at, None, "missing-goal-or-done"),
        ("a/b", at, Some("deliver"), "bad-id"),
        ("order", "2026-13-01T00:00:00Z", Some("deliver"), "bad-time"),
    ] {
        let mut args = vec![
            "cut", id, "--store", store.to_str().unwrap(), "--json", "--group", "lib",
            "--done-when", "verified", "--at", time, "--actor", "frey",
        ];
        if let Some(goal) = goal {
            args.extend(["--goal", goal]);
        }
        let (code, answer) = run(&args);
        assert_eq!(code, 3, "{rule}: {answer}");
        assert_eq!(answer["rule"], rule);
        assert!(!store.exists(), "{rule}");
    }
}

#[test]
fn first_cut_creates_store() {
    let store = temp_path();
    assert!(!store.exists());
    let (code, answer) = cut(&store, "order");
    assert_eq!(code, 0);
    assert_eq!(answer["ok"], true);
    assert!(store.join("order.json").is_file());
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn store_not_named_is_refused() {
    let (code, answer) = run(&["list", "--json"]);
    assert_eq!(code, 3);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["rule"], "store-not-named");
}

#[test]
fn torn_record_is_a_store_fault() {
    let store = temp_path();
    fs::create_dir(&store).unwrap();
    fs::write(store.join("order.json"), "{").unwrap();
    let (code, answer) = run(&["show", "order", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 5);
    assert_eq!(answer["ok"], false);
    assert_eq!(answer["error"], "torn");
    fs::remove_dir_all(store).unwrap();
}
