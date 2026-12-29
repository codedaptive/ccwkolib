use crate::command::Command;

const COMMANDS: &[(&str, Command)] = &[
    ("cut", Command::Cut),
    ("join", Command::Join),
    ("zone-test-pass", Command::ZoneTestPass),
    ("push-verified", Command::PushVerified),
    ("close", Command::Close),
    ("withdraw", Command::Withdraw),
    ("need", Command::Need),
    ("fail-landing", Command::FailLanding),
    ("result", Command::Result),
    ("evaluate", Command::Evaluate),
    ("correction", Command::Correction),
    ("feature", Command::Feature),
    ("add-dependency", Command::AddDependency),
    ("cleanup-pending", Command::CleanupPending),
    ("cleanup-resolved", Command::CleanupResolved),
    ("show", Command::Show),
    ("list", Command::List),
    ("failures", Command::Failures),
    ("set-name", Command::SetName),
    ("set-end", Command::SetEnd),
];

pub(crate) fn command_from_name(name: &str) -> Option<Command> {
    COMMANDS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, command)| *command)
}
