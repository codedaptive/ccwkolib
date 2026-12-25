use ccwkolib::{Removal, Step, TestOutcome};
use serde_json::Value;
use super::{strings, text};

pub fn step(name: &str, evidence: &Value) -> Step {
    match name {
        "join" => Step::Join { revision: text(&evidence["joined_revision"]), set: evidence["set"].as_str().map(String::from) },
        "zone_test_pass" => Step::ZoneTestPass { revision: text(&evidence["tested_revision"]), outcome: TestOutcome::Passed },
        "push_verified" => Step::PushVerified { pushed: text(&evidence["pushed_revision"]), remote: text(&evidence["remote_revision"]) },
        "close" => Step::Close { removal: removal(&evidence["folder_removal"]) },
        _ => panic!("unknown transition: {name}"),
    }
}
fn removal(value: &Value) -> Removal {
    match value["outcome"].as_str().unwrap_or("removed") {
        "removed" => Removal::Removed,
        "kept" => Removal::Kept(strings(&value["entries"])),
        _ => panic!("unknown removal: {value}"),
    }
}
