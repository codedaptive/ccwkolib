use super::exact_fields::exact_fields;
use super::optional_text_from_value::optional_text_from_value;
use super::tagged_value::tagged_value;
use super::text_from_value::text_from_value;
use super::texts_from_value::texts_from_value;
use crate::lifecycle::{Removal, Step, TestOutcome};
use serde_json::Value;

pub(crate) fn step_from_value(value: &Value) -> Result<Step, String> {
    match tagged_value(value, "step")? {
        ("join", body) => {
            let [revision, set] = exact_fields(body, "join", ["revision", "set"])?;
            Ok(Step::Join {
                revision: text_from_value(revision, "revision")?,
                set: optional_text_from_value(set, "set")?,
            })
        }
        ("zone_test_pass", body) => {
            let [revision, outcome] =
                exact_fields(body, "zone_test_pass", ["revision", "outcome"])?;
            Ok(Step::ZoneTestPass {
                revision: text_from_value(revision, "revision")?,
                outcome: outcome_from_value(outcome)?,
            })
        }
        ("push_verified", body) => {
            let [pushed, remote] = exact_fields(body, "push_verified", ["pushed", "remote"])?;
            Ok(Step::PushVerified {
                pushed: text_from_value(pushed, "pushed")?,
                remote: text_from_value(remote, "remote")?,
            })
        }
        ("close", body) => {
            let [removal] = exact_fields(body, "close", ["removal"])?;
            Ok(Step::Close {
                removal: removal_from_value(removal)?,
            })
        }
        ("withdraw", body) => {
            let [reason] = exact_fields(body, "withdraw", ["reason"])?;
            Ok(Step::Withdraw {
                reason: text_from_value(reason, "reason")?,
            })
        }
        (other, _) => Err(format!("step has the unknown value {other:?}")),
    }
}

fn outcome_from_value(value: &Value) -> Result<TestOutcome, String> {
    match value.as_str() {
        Some("passed") => Ok(TestOutcome::Passed),
        Some("failed") => Ok(TestOutcome::Failed),
        _ => Err(format!("outcome has the unknown value {value}")),
    }
}

fn removal_from_value(value: &Value) -> Result<Removal, String> {
    if value == "removed" {
        return Ok(Removal::Removed);
    }
    match tagged_value(value, "removal")? {
        ("kept", paths) => Ok(Removal::Kept(texts_from_value(paths, "kept")?)),
        ("failed", body) => {
            let [error] = exact_fields(body, "failed", ["error"])?;
            Ok(Removal::Failed {
                error: text_from_value(error, "error")?,
            })
        }
        (other, _) => Err(format!("removal has the unknown value {other:?}")),
    }
}
