use crate::lifecycle::{Removal, Step, TestOutcome};
use serde_json::{json, Value};

pub(crate) fn step_value(step: &Step) -> Value {
    match step {
        Step::Join { revision, set } => json!({ "join": { "revision": revision, "set": set } }),
        Step::ZoneTestPass { revision, outcome } => json!({
            "zone_test_pass": { "revision": revision, "outcome": outcome_name(*outcome) }
        }),
        Step::PushVerified { pushed, remote } => json!({
            "push_verified": { "pushed": pushed, "remote": remote }
        }),
        Step::Close { removal } => json!({ "close": { "removal": removal_value(removal) } }),
        Step::Withdraw { reason } => json!({ "withdraw": { "reason": reason } }),
    }
}

fn outcome_name(outcome: TestOutcome) -> &'static str {
    match outcome {
        TestOutcome::Passed => "passed",
        TestOutcome::Failed => "failed",
    }
}

fn removal_value(removal: &Removal) -> Value {
    match removal {
        Removal::Removed => json!("removed"),
        Removal::Kept(paths) => json!({ "kept": paths }),
        Removal::Failed { error } => json!({ "failed": { "error": error } }),
    }
}
