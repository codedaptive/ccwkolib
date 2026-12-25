mod cli_support;

use cli_support::{cut, run, temp_path};
use std::fs;

#[test]
fn usage_errors_exit_2() {
    let cases = [
        vec![],
        vec!["unknown"],
        vec!["show"],
        vec!["show", "one", "two"],
        vec!["list", "--unknown"],
        vec!["show", "one", "--store"],
        vec!["zone-test-pass", "one", "--outcome", "maybe"],
        vec!["close", "one"],
        vec!["close", "one", "--removed", "--kept", "x"],
        vec!["cut", "one", "--partner", "{"],
    ];
    for args in cases {
        let (code, answer) = run(&args);
        assert_eq!(code, 2, "{args:?}: {answer}");
        assert_eq!(answer["ok"], false, "{args:?}");
        assert_eq!(answer["error"], "usage", "{args:?}");
    }
}

#[test]
fn blank_evidence_is_refused_by_the_library() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let rows: [(&[&str], &str); 4] = [
        (&["--actor", "frey"], "evidence-missing"),
        (&["--actor", "frey", "--at", ""], "evidence-missing"),
        (&["--actor", "", "--at", "2026-12-25T10:00:00Z"], "evidence-missing"),
        (&["--actor", "frey", "--at", "2026-12-25"], "bad-time"),
    ];
    for (report, rule) in rows {
        let mut args = vec!["join", "order", "--store", store.to_str().unwrap(), "--json", "--revision", "rev"];
        args.extend_from_slice(report);
        let (code, answer) = run(&args);
        assert_eq!(code, 3, "{report:?}: {answer}");
        assert_eq!(answer["ok"], false);
        assert_eq!(answer["rule"], rule);
    }
    fs::remove_dir_all(store).unwrap();
}

#[test]
fn set_end_never_named_not_found() {
    let store = temp_path();
    assert_eq!(cut(&store, "order").0, 0);
    let (code, answer) = run(&["set-end", "ghost", "--store", store.to_str().unwrap(), "--json", "--at", "2026-12-25T10:00:00Z"]);
    assert_eq!(code, 4, "{answer}");
    assert_eq!(answer["error"], "not-found");
    assert!(!store.join("sets").exists());
    fs::remove_dir_all(store).unwrap();
}
