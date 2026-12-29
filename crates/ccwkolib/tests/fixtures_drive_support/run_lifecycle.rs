use ccwkolib::{apply, cut, CutRequest, Partner, Report};
use serde_json::{json, Value};
use super::{lifecycle_json, lifecycle_record, step, strings, text};

fn refusal_rule(input: &Value, refused: &Value) -> Result<&'static str, String> {
    let transition = refused["transition"].as_str().unwrap_or_else(|| input["operation"].as_str().unwrap());
    let from = refused["from"].as_str().unwrap_or_else(|| input["record"]["state"].as_str().unwrap());
    if transition != input["operation"] || from != input["record"]["state"] {
        return Err("refused transition or state differs from fixture input".into());
    }
    let joined = input["record"]["history"].as_array().is_some_and(|history|
        history.iter().any(|entry| entry["transition"] == "join"));
    if transition == "join" && joined { return Ok("already-joined"); }
    if matches!((transition, from), ("join", "cut") | ("zone_test_pass", "joined") |
        ("push_verified", "zone_tested") | ("close", "pushed" | "closed") |
        ("withdraw", "cut" | "joined" | "withdrawn")) {
        return Err(format!("spec permits {transition} from {from}"));
    }
    Ok("transition-not-allowed")
}

fn run_cut(case: &Value) -> Vec<String> {
    let input = &case["input"];
    let values = if input["operation"] == "cut_then_show" { &input["cut"] } else { input };
    let partners = values["partners"].as_array().map(|items| items.iter().map(|partner| Partner {
        group: text(&partner["group"]),
        work_order: partner["work_order"].as_str().map(str::to_owned),
        observed_revision: text(&partner["observed_revision"]),
    }).collect());
    let request = CutRequest {
        id: text(&values["id"]), group: text(&values["group"]), parent: None, dependencies: vec![], attempt_of: None,
        goal: values["goal"].as_str().map(str::to_owned),
        done_when: values["done_when"].as_str().map(str::to_owned),
        declared_paths: strings(&values["declared_paths"]), partners, folder: None,
    };
    let report = Report {
        at: values["time"].as_str().unwrap_or("2025-12-02T00:00:00Z").into(),
        actor: values["actor"].as_str().unwrap_or("fixture").into(), evidence: vec![],
    };
    let result = cut(&[], request, report);
    if case["expected"].get("refused").is_some() {
        return match result {
            Err(refusal) if refusal.rule == "missing-goal-or-done" => vec![],
            Err(refusal) => vec![format!("expected missing-goal-or-done, got {}", refusal.rule)],
            Ok(order) => vec![format!("expected refusal and no record, got {order:?}")],
        };
    }
    match result {
        Err(refusal) => vec![format!("unexpected cut refusal: {refusal:?}")],
        Ok(order) => {
            let actual = json!({"id": order.id, "group": order.group,
                "partners": order.partners.iter().map(|partner| json!({
                    "group": partner.group, "work_order": partner.work_order,
                    "observed_revision": partner.observed_revision,
                })).collect::<Vec<_>>()});
            let expected = &case["expected"]["result_includes"];
            if actual == *expected { vec![] } else { vec![format!("cut result: expected {expected}, got {actual}")] }
        }
    }
}

pub fn run_lifecycle(case: &Value) -> Vec<String> {
    let input = &case["input"];
    if matches!(input["operation"].as_str(), Some("cut" | "cut_then_show")) {
        return run_cut(case);
    }
    let expected = &case["expected"];
    let order = lifecycle_record(&input["record"]);
    let result = apply(&order, step(input["operation"].as_str().unwrap(), &input["evidence"]), Report {
        at: input["time"].as_str().unwrap_or("2025-12-02T00:00:00Z").into(),
        actor: input["actor"].as_str().unwrap_or("fixture").into(), evidence: vec![],
    });
    if let Some(refused) = expected.get("refused") {
        let rule = match refusal_rule(input, refused) {
            Ok(rule) => rule,
            Err(error) => return vec![error],
        };
        return match result {
            Ok(updated) => vec![format!("expected {rule} refusal, got {updated:?}")],
            Err(refusal) => {
                let mut errors = Vec::new();
                if refusal.rule != rule { errors.push(format!("rule: expected {rule}, got {}", refusal.rule)); }
                let record = lifecycle_json(&order);
                if let Some(wanted) = expected.get("record") {
                    if record != *wanted { errors.push(format!("unchanged record: expected {wanted}, got {record}")); }
                }
                if let Some(state) = expected.get("state") {
                    if record["state"] != *state { errors.push(format!("state: expected {state}, got {}", record["state"])); }
                }
                errors
            }
        };
    }
    match result {
        Err(refusal) => vec![format!("unexpected refusal: {refusal:?}")],
        Ok(updated) => {
            let actual = lifecycle_json(&updated);
            if actual == expected["result"] { vec![] }
            else { vec![format!("result: expected {}, got {actual}", expected["result"])] }
        }
    }
}
