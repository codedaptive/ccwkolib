mod cli_support;

use serde_json::{json, Value};
use std::{fs, process::Command};

#[test]
fn correction_reports_store_free_decisions_and_usage_errors() {
    let fixture = cli_support::temp_path();
    fs::create_dir(&fixture).unwrap();
    let input = fixture.join("input.json");
    let cases = [
        ("first", json!({"root":"0001343-b-07","submission_id":"s1","attempt_of":null,
            "revision":"r1","threshold":4,"history":[]}).to_string(), false,
            0, json!({"ok":true,"number":1,"successor":"0001343-b-07-01","disposition":"issue","replay":false})),
        ("refer", json!({"root":"0001343-b-07","submission_id":"s1","attempt_of":null,
            "revision":"r1","threshold":1,"history":[]}).to_string(), false,
            0, json!({"ok":true,"number":1,"successor":"0001343-b-07-01","disposition":"refer","replay":false})),
        ("replay", json!({"root":"0001343-b-07","submission_id":"s2","attempt_of":"0001343-b-07-01",
            "revision":"r2","threshold":1,"history":[
                {"submission_id":"s1","revision":"r1","evidence":"finding-1","at":"2026-12-29T10:00:00Z"},
                {"submission_id":"s2","revision":"r2","evidence":"finding-2","at":"2026-12-29T11:00:00Z","number":2,"disposition":"issue"}
            ]}).to_string(), false,
            0, json!({"ok":true,"number":2,"successor":"0001343-b-07-02","disposition":"issue","replay":true})),
        ("duplicate-field", r#"{"root":"one","root":"two","submission_id":"s1","attempt_of":null,"revision":"r1","threshold":4,"history":[]}"#.into(), false,
            2, json!(null)),
        ("conflicting-identity", json!({"root":"0001343-b-07","submission_id":"s1","attempt_of":null,
            "revision":"r2","threshold":4,"history":[
                {"submission_id":"s1","revision":"r1","evidence":"finding-1","at":"2026-12-29T10:00:00Z"}
            ]}).to_string(), false, 2, json!(null)),
        ("store-flag", json!({"root":"0001343-b-07","submission_id":"s1","attempt_of":null,
            "revision":"r1","threshold":4,"history":[]}).to_string(), true, 2, json!(null)),
    ];
    for (name, text, with_store, expected_exit, expected) in cases {
        fs::write(&input, &text).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccwko"));
        command.current_dir(&fixture).args(["correction", "--input", "input.json", "--json"]);
        if with_store { command.args(["--store", "store"]); }
        let output = command.output().unwrap();
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(expected_exit), "{name}: {answer}");
        if expected_exit == 0 {
            assert_eq!(answer, expected, "{name}");
        } else {
            assert_eq!(answer["ok"], false, "{name}: {answer}");
            assert_eq!(answer["error"], "usage", "{name}: {answer}");
        }
        assert_eq!(fs::read_to_string(&input).unwrap(), text, "{name}");
        assert_eq!(fs::read_dir(&fixture).unwrap().count(), 1, "{name}");
    }
    fs::remove_dir_all(fixture).unwrap();
}
