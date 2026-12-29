use crate::command::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlagKind {
    Bare,
    Single,
    Repeated,
}

impl FlagKind {
    pub(crate) fn of(command: Command, flag: &str) -> Option<FlagKind> {
        match (command, flag) {
            (_, "--json") | (Command::Close, "--removed") => Some(FlagKind::Bare),
            (Command::Correction, "--input") => Some(FlagKind::Single),
            (Command::Correction, _) => None,
            (_, "--store")
            | (Command::Join | Command::List, "--set")
            | (Command::SetName | Command::SetEnd, "--at") => Some(FlagKind::Single),
            (Command::SetName, "--member") => Some(FlagKind::Repeated),
            (Command::Evaluate, flag) => match flag {
                "--transition" | "--parent" | "--revision" | "--scope" | "--policy" | "--order"
                | "--results" => Some(FlagKind::Single),
                "--revision-of" => Some(FlagKind::Repeated),
                _ => None,
            },
            (Command::Result, "--result-id" | "--name" | "--outcome" | "--revision" | "--scope"
                | "--supersedes") => Some(FlagKind::Single),
            (
                Command::Show
                | Command::Feature
                | Command::CleanupPending
                | Command::List
                | Command::Failures
                | Command::SetName
                | Command::SetEnd,
                _,
            ) => None,
            (_, "--at" | "--actor")
            | (Command::AddDependency, "--depends-on")
            | (
                Command::Cut,
                "--group" | "--goal" | "--done-when" | "--parent" | "--attempt-of" | "--folder",
            )
            | (Command::Join | Command::ZoneTestPass, "--revision")
            | (Command::ZoneTestPass, "--outcome")
            | (Command::PushVerified, "--pushed" | "--remote")
            | (Command::Close, "--clean-failed")
            | (Command::Withdraw, "--reason")
            | (Command::FailLanding, "--detail") => Some(FlagKind::Single),
            (_, "--evidence")
            | (Command::Cut | Command::Need, "--path")
            | (Command::Cut, "--partner" | "--depends-on")
            | (Command::Close, "--kept") => Some(FlagKind::Repeated),
            _ => None,
        }
    }
}
