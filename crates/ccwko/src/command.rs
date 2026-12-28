#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    Cut,
    Join,
    ZoneTestPass,
    PushVerified,
    Close,
    Withdraw,
    Need,
    FailLanding,
    Result,
    Evaluate,
    Show,
    List,
    Failures,
    SetName,
    SetEnd,
}
