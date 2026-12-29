use crate::SetAction;
use ccwkolib::{CutRequest, Removal, Report, TestOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Cut { request: CutRequest, report: Report },
    Join { id: String, revision: String, set: Option<String>, report: Report },
    ZoneTestPass { id: String, revision: String, outcome: TestOutcome, report: Report },
    PushVerified { id: String, pushed: String, remote: String, report: Report },
    Close { id: String, removal: Removal, report: Report },
    Withdraw { id: String, reason: String, report: Report },
    Need { id: String, paths: Vec<String>, report: Report },
    FailLanding { id: String, detail: String, report: Report },
    Result {
        id: String,
        result_id: String,
        name: String,
        outcome: String,
        revision: String,
        scope: String,
        supersedes: Option<String>,
        report: Report,
    },
    Evaluate {
        transition: String,
        parent: String,
        scope: String,
        revision: String,
        revision_of: Vec<(String, String)>,
        policy: String,
        results: Option<String>,
        order: Option<String>,
    },
    Correction { input: String },
    Feature { parent: String },
    AddDependency { consumer: String, producer: String, report: Report },
    CleanupPending,
    CleanupResolved { id: String, report: Report },
    Show { id: String },
    List,
    Failures,
    Set(SetAction),
}
