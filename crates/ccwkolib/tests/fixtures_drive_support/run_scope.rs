use ccwkolib::{add_needs, check_paths, encode_need_line, gaps, need_path, parse_need_log, NeedEntry, Report};
use serde_json::{json, Value};
use super::{scope_record, strings, text};

fn need(value: &Value) -> NeedEntry {
    NeedEntry { at: text(&value["time"]), path: text(&value["path"]), actor: text(&value["actor"]) }
}
fn need_json(entry: &NeedEntry) -> Value {
    json!({"time": entry.at, "path": entry.path, "actor": entry.actor})
}

fn compare(label: &str, actual: Value, expected: &Value) -> Vec<String> {
    if actual == *expected { vec![] } else { vec![format!("{label}: expected {expected}, got {actual}")] }
}
fn path_reason(path: &str, reason: &str) -> Vec<String> {
    let mut required = vec![format!("{path:?}")];
    if path.contains(['\n', '\r']) {
        required.push("line break".into());
    } else if path.trim_end_matches('/') == "." {
        required.push("whole tree".into());
    } else {
        for component in path.trim_end_matches('/').split('/') {
            match component {
                ".." => required.push("\"..\"".into()),
                "." => required.push("\".\"".into()),
                "" => required.push("empty".into()),
                _ => {}
            }
        }
    }
    required.into_iter().filter(|part| !reason.contains(part))
        .map(|part| format!("refusal for {path:?} does not name {part:?}: {reason}"))
        .collect()
}
fn report(input: &Value) -> Report {
    Report { at: input["time"].as_str().unwrap_or("2025-12-02T00:00:00Z").into(),
        actor: input["actor"].as_str().unwrap_or("fixture").into(), evidence: vec![] }
}
fn check_case(input: &Value, expected: &Value) -> Vec<String> {
    let paths = strings(&input["paths"]);
    let result = check_paths(&paths, need_path);
    let mut errors = Vec::new();
    match result {
        Ok(clean) => {
            errors.extend(compare("clean paths", json!(clean), &expected["clean"]));
            errors.extend(compare("refused paths", json!([]), &expected["refused"]));
        }
        Err(refused) => {
            let wanted: Vec<Value> = expected["refused"].as_array().unwrap().iter().map(|v| v["path"].clone()).collect();
            errors.extend(compare("refused paths", json!(refused.iter().map(|r| &r.path).collect::<Vec<_>>()), &json!(wanted)));
            for refusal in &refused { errors.extend(path_reason(&refusal.path, &refusal.reason)); }
            let valid: Vec<String> = paths.iter().filter(|path| need_path(path).is_ok()).cloned().collect();
            let clean = if valid.is_empty() { vec![] } else { check_paths(&valid, need_path).unwrap() };
            errors.extend(compare("clean paths", json!(clean), &expected["clean"]));
        }
    }
    errors
}
fn need_call(case: &Value) -> Vec<String> {
    let input = &case["input"];
    let expected = &case["expected"];
    let order = scope_record(&Value::Null);
    let paths = strings(&input["paths"]);
    match add_needs(&order, &paths, &report(input)) {
        Ok(updated) => {
            if expected.get("refused").is_some() { return vec!["expected refusal, got success".into()]; }
            compare("needed paths", json!(updated.needs.iter().map(|n| &n.path).collect::<Vec<_>>()), &expected["result"])
        }
        Err(refusal) => {
            if expected.get("refused").is_none() { return vec![format!("unexpected refusal: {refusal:?}")]; }
            let rule = if paths.is_empty() { "no-paths" } else { "bad-path" };
            let mut errors = compare("refusal rule", json!(refusal.rule), &json!(rule));
            if paths.is_empty() && !refusal.reason.contains("no path") {
                errors.push(format!("refusal does not name the empty call: {}", refusal.reason));
            }
            if !paths.is_empty() {
                let named = expected["refused"]["reason_contains"][0].as_str().unwrap();
                let path: String = serde_json::from_str(named).unwrap();
                errors.extend(path_reason(&path, &refusal.reason));
                if case["name"] == "need_call_names_first_refused_path" {
                    errors.extend(path_reason(paths.last().unwrap(), &refusal.reason));
                }
            }
            errors
        }
    }
}
fn add_case(case: &Value) -> Vec<String> {
    let input = &case["input"];
    let expected = &case["expected"];
    let order = scope_record(&input["record"]);
    let path = text(&input["path"]);
    let updated = match add_needs(&order, std::slice::from_ref(&path), &report(input)) {
        Ok(updated) => updated, Err(e) => return vec![format!("unexpected refusal: {e:?}")],
    };
    if input["operation"] == "need_record_for" {
        return compare("need entry", need_json(updated.needs.last().unwrap()), &expected["result"]);
    }
    if case["name"] == "need_already_recorded_adds_nothing" {
        let mut paths = strings(&input["record"]["needed_paths"]);
        paths.push(path);
        return compare("append repeated need", json!(updated.needs.iter().map(|n| &n.path).collect::<Vec<_>>()), &json!(paths));
    }
    if let Some(includes) = expected.get("result_includes") {
        return compare("unchanged fields", json!({"id": updated.id, "group": updated.group,
            "declared_paths": updated.declared_paths, "parent": updated.parent}), includes);
    }
    compare("needed paths", json!(updated.needs.iter().map(|n| &n.path).collect::<Vec<_>>()), &expected["result"]["needed_paths"])
}
pub fn run_scope(case: &Value) -> Vec<String> {
    let input = &case["input"];
    let expected = &case["expected"];
    match input["operation"].as_str().unwrap() {
        "need_path" => match need_path(input["path"].as_str().unwrap()) {
            Ok(path) => compare("path", json!(path), &expected["result"]),
            Err(refusal) => {
                if expected.get("refused").is_none() { return vec![format!("unexpected refusal: {refusal:?}")]; }
                path_reason(input["path"].as_str().unwrap(), &refusal.reason)
            }
        },
        "check_need_paths" => check_case(input, &expected["result"]),
        "need_paths" => need_call(case),
        "add_needed" | "need_record_for" => add_case(case),
        "gaps" => {
            let order = scope_record(&input["record"]);
            compare("gaps", json!(gaps(&order.declared_paths, &order.needs)), &expected["result"])
        },
        "parse_need_log" => {
            let log = parse_need_log(input["text"].as_str().unwrap());
            compare("need log", json!({"needs": log.entries.iter().map(need_json).collect::<Vec<_>>(), "unreadable": log.unreadable}), &expected["result"])
        },
        "need_line_round_trip" => {
            let lines: Vec<String> = input["needs"].as_array().unwrap().iter().map(need).map(|n| encode_need_line(&n)).collect();
            let log = parse_need_log(&lines.join("\n"));
            compare("need log round trip", json!({"lines": lines, "needs": log.entries.iter().map(need_json).collect::<Vec<_>>(), "unreadable": log.unreadable}), &expected["result"])
        },
        operation => vec![format!("unsupported scope operation: {operation}")],
    }
}
