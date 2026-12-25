mod cli_support;

use cli_support::{action, cut, run, temp_path};
use serde_json::json;
use std::fs;

#[test]
fn list_returns_all_open_in_one_call() {
    let store = temp_path();
    for id in ["alpha", "bravo", "closed", "withdrawn"] {
        assert_eq!(cut(&store, id).0, 0);
    }
    for (command, flags) in [
        ("join", vec!["--revision", "rev"]),
        ("zone-test-pass", vec!["--revision", "rev"]),
        ("push-verified", vec!["--pushed", "rev", "--remote", "rev"]),
        ("close", vec!["--removed"]),
    ] {
        assert_eq!(action(&store, command, "closed", &flags).0, 0);
    }
    assert_eq!(action(&store, "withdraw", "withdrawn", &["--reason", "cancelled"]).0, 0);
    let (code, answer) = run(&["list", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0);
    assert_eq!(answer["ok"], true);
    let mut ids: Vec<_> = answer["orders"].as_array().unwrap().iter().map(|item| item["record"]["id"].as_str().unwrap()).collect();
    ids.sort();
    assert_eq!(ids, ["alpha", "bravo"]);
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn list_includes_partners_outcomes_and_gaps() {
    let store = temp_path();
    let path = store.to_str().unwrap();
    assert_eq!(run(&["cut", "order", "--store", path, "--json", "--group", "lib", "--goal", "deliver", "--done-when", "verified", "--at", "2026-12-25T10:00:00Z", "--actor", "frey", "--path", "src", "--partner", r#"{"group":"one","work_order":"wo-one","observed_revision":"rev-one"}"#, "--partner", r#"{"group":"two","observed_revision":"rev-two"}"#]).0, 0);
    assert_eq!(action(&store, "join", "order", &["--revision", "rev"]).0, 0);
    assert_eq!(action(&store, "need", "order", &["--path", "docs", "--path", "src/a", "--path", "src"]).0, 0);
    assert_eq!(action(&store, "fail-landing", "order", &["--detail", "conflict"]).0, 0);
    let (code, answer) = run(&["list", "--store", path, "--json"]);
    assert_eq!(code, 0);
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["orders"].as_array().unwrap().len(), 1);
    let item = &answer["orders"][0];
    assert_eq!(item["record"]["partners"], json!([
        {"group":"one","work_order":"wo-one","observed_revision":"rev-one"},
        {"group":"two","work_order":null,"observed_revision":"rev-two"}
    ]));
    assert_eq!(item["gaps"], json!(["docs", "src/a"]));
    assert_eq!(item["last_outcomes"]["join"], json!({"at":"2026-12-25T10:00:00Z","actor":"frey","event":{"step":{"join":{"revision":"rev","set":null}}},"priority":"routine","evidence":[]}));
    assert_eq!(item["last_outcomes"]["zone_test"], json!(null));
    assert_eq!(item["last_outcomes"]["failed_landing"], json!({"at":"2026-12-25T10:00:00Z","actor":"frey","event":{"failed_landing":{"detail":"conflict"}},"priority":"one","evidence":[]}));
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn list_set_returns_ordered_members_and_records() {
    let store = temp_path();
    let path = store.to_str().unwrap();
    let mut records = Vec::new();
    for (id, group) in [("app-1", "app"), ("web-1", "web")] {
        let (code, answer) = run(&["cut", id, "--store", path, "--group", group, "--goal", "deliver", "--done-when", "verified", "--at", "2026-12-25T10:00:00Z", "--actor", "frey"]);
        assert_eq!(code, 0, "{answer}");
        records.push(answer["record"].clone());
    }
    assert_eq!(run(&["set-name", "pair", "--store", path, "--member", "app/app-1", "--member", "web/web-1", "--at", "2026-12-25T10:00:00Z"]).0, 0);
    let (code, answer) = run(&["list", "--set", "pair", "--store", path, "--json"]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer, json!({"ok":true,"set":{"name":"pair","members":[{"group":"app","work_order":"app-1","released_at":null},{"group":"web","work_order":"web-1","released_at":null}],"named_at":"2026-12-25T10:00:00Z","squashed":{},"ended_at":null},"members":[{"group":"app","work_order":"app-1","record":records[0]},{"group":"web","work_order":"web-1","record":records[1]}]}));
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn list_set_member_without_record_is_null() {
    for torn in [false, true] {
        let store = temp_path();
        let path = store.to_str().unwrap();
        let (code, present) = run(&["cut", "app-1", "--store", path, "--group", "app", "--goal", "deliver", "--done-when", "verified", "--at", "2026-12-25T10:00:00Z", "--actor", "frey"]);
        assert_eq!(code, 0, "{present}");
        if torn {
            fs::write(store.join("web-1.json"), "{").unwrap();
        }
        assert_eq!(run(&["set-name", "pair", "--store", path, "--member", "app/app-1", "--member", "web/web-1", "--at", "2026-12-25T10:00:00Z"]).0, 0, "torn={torn}");
        let (code, answer) = run(&["list", "--set", "pair", "--store", path, "--json"]);
        assert_eq!(code, 0, "torn={torn}: {answer}");
        assert_eq!(answer["ok"], true);
        assert_eq!(answer["members"], json!([{"group":"app","work_order":"app-1","record":present["record"]},{"group":"web","work_order":"web-1","record":null}]));
        fs::remove_dir_all(store).unwrap();
    }
}

#[test]
fn list_set_never_named_is_not_found() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = run(&["list", "--set", "ghost", "--store", store.to_str().unwrap(), "--json"]);
    assert_eq!(code, 4, "{answer}");
    assert_eq!(answer["error"], "not-found");
    assert!(answer["reason"].as_str().unwrap().contains("set ghost"));
    fs::remove_dir_all(store).unwrap();
}
