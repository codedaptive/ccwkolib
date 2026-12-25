use super::{lifecycle_json, strings};
use ccwkolib::WorkOrder;
use serde_json::Value;

pub fn assert_record(saved: &WorkOrder, expected: &Value) {
    let actual = lifecycle_json(saved);
    for (key, wanted) in expected.as_object().unwrap() {
        match key.as_str() {
            "expanded_paths" | "base" | "group_boundary" => continue,
            "declared_paths" => assert_eq!(saved.declared_paths, strings(wanted)),
            "history" => check_history(&actual[key], wanted),
            _ => assert_eq!(actual[key], *wanted, "{key}"),
        }
    }
}

fn check_history(actual: &Value, expected: &Value) {
    let actual = actual.as_array().unwrap();
    let expected = expected.as_array().unwrap();
    assert_eq!(actual.len(), expected.len());
    for (entry, fields) in actual.iter().zip(expected) {
        for (field, wanted) in fields.as_object().unwrap() {
            if field == "reason" {
                let removal = &entry["evidence"]["folder_removal"];
                assert_eq!(removal["outcome"], "kept");
                let (_, entries) = wanted.as_str().unwrap().rsplit_once(": ").unwrap();
                assert_eq!(strings(&removal["entries"]), entries.split(", ").collect::<Vec<_>>());
            } else {
                assert_eq!(entry[field], *wanted, "history.{field}");
            }
        }
    }
}
