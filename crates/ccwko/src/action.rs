use ccwkolib::{CutRequest, Removal, Report, SetMember, TestOutcome};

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
    Show { id: String },
    List,
    ListSet { name: String },
    Failures,
    SetName { name: String, members: Vec<SetMember>, at: String },
    SetEnd { name: String, at: String },
}
