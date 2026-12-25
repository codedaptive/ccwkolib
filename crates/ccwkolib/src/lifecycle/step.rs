use super::{Removal, TestOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Join {
        revision: String,
        set: Option<String>,
    },
    ZoneTestPass {
        revision: String,
        outcome: TestOutcome,
    },
    PushVerified { pushed: String, remote: String },
    Close { removal: Removal },
    Withdraw { reason: String },
}
