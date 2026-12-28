mod cli_support;

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        if self.0.is_dir() {
            fs::remove_dir_all(&self.0).unwrap();
        } else if self.0.exists() {
            fs::remove_file(&self.0).unwrap();
        }
    }
}

fn fixture_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ccwkolib/tests/fixtures/promotion")
}

fn flag(args: &mut Vec<String>, name: &str, value: &str) {
    args.push(format!("--{name}"));
    args.push(value.to_owned());
}

fn fields(args: &mut Vec<String>, step: &Value, names: &[(&str, &str)]) {
    for (key, name) in names {
        flag(args, name, step[*key].as_str().unwrap());
    }
}

fn evaluate_args(args: &mut Vec<String>, case: &Value, step: &Value, store: &Path, policy: &Path, results: &Path) {
    fields(args, step, &[("transition", "transition"), ("parent", "parent"), ("revision", "revision"), ("scope", "scope")]);
    fs::write(policy, serde_json::to_vec(step.get("policy").unwrap_or(&case["policy"])).unwrap()).unwrap();
    flag(args, "policy", policy.to_str().unwrap());
    if let Some(revisions) = step.get("revision_of") {
        for (name, revision) in revisions.as_object().unwrap() {
            flag(args, "revision-of", &format!("{name}={}", revision.as_str().unwrap()));
        }
    }
    let mut combined = case["results"].as_array().unwrap().clone();
    if let Some(extra) = step.get("results") {
        combined.extend(extra.as_array().unwrap().iter().cloned());
    }
    if let Some(order) = step.get("order") {
        flag(args, "order", order.as_str().unwrap());
        flag(args, "store", store.to_str().unwrap());
    }
    if step.get("order").is_none() || !combined.is_empty() {
        fs::write(results, serde_json::to_vec(&combined).unwrap()).unwrap();
        flag(args, "results", results.to_str().unwrap());
    }
}

fn step_args(case: &Value, step: &Value, store: &Path, policy: &Path, results: &Path) -> Vec<String> {
    let operation = step["operation"].as_str().unwrap();
    let mut args = vec![operation.to_owned()];
    if operation == "evaluate" {
        evaluate_args(&mut args, case, step, store, policy, results);
    } else {
        args.push(step["id"].as_str().unwrap().to_owned());
        let names: &[(&str, &str)] = match operation {
            "cut" => &[("group", "group"), ("goal", "goal"), ("done_when", "done-when")],
            "join" => &[("revision", "revision")],
            "zone-test-pass" => &[("revision", "revision"), ("outcome", "outcome")],
            "push-verified" => &[("pushed", "pushed"), ("remote", "remote")],
            "withdraw" => &[("reason", "reason")],
            "result" => &[("result_id", "result-id"), ("name", "name"), ("outcome", "outcome"), ("revision", "revision"), ("scope", "scope")],
            "close" => &[],
            _ => panic!("unknown operation {operation}"),
        };
        fields(&mut args, step, names);
        if operation == "close" {
            assert_eq!(step["removal"], "removed");
            args.push("--removed".to_owned());
        }
        fields(&mut args, step, &[("at", "at"), ("actor", "actor")]);
        if let Some(evidence) = step.get("evidence") {
            for item in evidence.as_array().unwrap() {
                flag(&mut args, "evidence", item.as_str().unwrap());
            }
        }
        if let Some(supersedes) = step.get("supersedes") {
            flag(&mut args, "supersedes", supersedes.as_str().unwrap());
        }
        flag(&mut args, "store", store.to_str().unwrap());
    }
    args.push("--json".to_owned());
    args
}

fn drive(name: &str) {
    let case: Value = serde_json::from_slice(&fs::read(fixture_folder().join(format!("{name}.json"))).unwrap()).unwrap();
    let steps = case["request"].as_array().unwrap();
    let expected = case["expected"].as_array().unwrap();
    assert_eq!(steps.len(), expected.len(), "fixture {name}");
    let store = Temporary(cli_support::temp_path());
    let policy = Temporary(cli_support::temp_path());
    let results = Temporary(cli_support::temp_path());
    for (index, (step, expected)) in steps.iter().zip(expected).enumerate() {
        let args = step_args(&case, step, &store.0, &policy.0, &results.0);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ccwko")).args(&args).output().unwrap();
        let context = format!("fixture {name}, step {index}, operation {}, argv {args:?}, stdout {}, stderr {}", step["operation"], String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert_eq!(output.status.code().map(i64::from), expected["exit_code"].as_i64(), "{context}");
        let actual: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| panic!("{context}, invalid JSON: {error}"));
        if let Some(answer) = expected.get("answer") {
            assert_eq!(&actual, answer, "{context}");
        } else if expected["ok"] == false {
            assert_eq!(actual["ok"], expected["ok"], "{context}");
            assert_eq!(actual["rule"], expected["rule"], "{context}");
            if let Some(reason) = expected.get("reason_contains") {
                assert!(actual["reason"].as_str().unwrap().contains(reason.as_str().unwrap()), "{context}");
            }
        } else {
            assert_eq!(actual["ok"], expected["ok"], "{context}");
            assert_eq!(actual["record"]["state"], expected["state"], "{context}");
            let history = actual["record"]["history"].as_array().unwrap();
            assert_eq!(u64::try_from(history.len()).unwrap(), expected["history_entries"].as_u64().unwrap(), "{context}");
            if let Some(removal) = expected.get("removal") {
                assert_eq!(&history.last().unwrap()["event"]["step"]["close"]["removal"], removal, "{context}");
            }
        }
    }
}

macro_rules! fixtures {
    ($($name:ident),+ $(,)?) => {
        const FIXTURES: &[&str] = &[$(stringify!($name)),+];
        $(#[test] fn $name() { drive(stringify!($name)); })+
    };
}

fixtures!(
    alternative_satisfies,
    bad_policy_refused,
    batch_tip_and_members,
    carried_forward_result,
    checkpoint_push_needs_no_policy,
    close_and_cleanup_while_promotion_blocked,
    different_parent_requirements,
    docs_approver_listed,
    either_list_hotfix,
    equal_time_fail_wins,
    fail_at_current_after_old_pass,
    failed_required_test,
    held_until_fix_folded,
    ineligible_is_ok_exit_0,
    later_pass_after_fail,
    other_scope_ignored,
    partner_moved_goes_stale,
    per_requirement_revision,
    result_on_closed_order,
    revoked_by_superseding_fail,
    stale_revision,
    supersession_beats_timestamp,
    unauthorized_agent_report,
    unknown_transition_refused,
    withdrawn_order_still_evaluates,
    zone_pass_falls_short_for_integration,
);

#[test]
fn every_fixture_file_has_a_test() {
    let names: BTreeSet<_> = fs::read_dir(fixture_folder()).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned()).collect();
    let listed: BTreeSet<_> = FIXTURES.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(FIXTURES.len(), 26);
    assert_eq!(listed.len(), 26);
    assert_eq!(names, listed);
}
