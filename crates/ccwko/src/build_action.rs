use crate::command::Command;
use crate::parse_member::parse_member;
use crate::parse_partner::parse_partner;
use crate::parse_removal::parse_removal;
use crate::{usage_reply, Action, Reply, SetAction};
use ccwkolib::{CutRequest, Report, TestOutcome};
use std::collections::BTreeMap;

type Flags = BTreeMap<String, Vec<String>>;

pub(crate) fn build_action(command: Command, id: String, flags: &mut Flags) -> Result<Action, Reply> {
    let report = Report {
        at: text(flags, "--at"),
        actor: text(flags, "--actor"),
        evidence: all(flags, "--evidence"),
    };
    Ok(match command {
        Command::Cut => Action::Cut { request: cut_request(id, flags)?, report },
        Command::Join => Action::Join {
            id,
            revision: text(flags, "--revision"),
            set: single(flags, "--set"),
            report,
        },
        Command::ZoneTestPass => Action::ZoneTestPass {
            id,
            revision: text(flags, "--revision"),
            outcome: outcome(flags)?,
            report,
        },
        Command::PushVerified => Action::PushVerified {
            id,
            pushed: text(flags, "--pushed"),
            remote: text(flags, "--remote"),
            report,
        },
        Command::Close => Action::Close { id, removal: parse_removal(flags)?, report },
        Command::Withdraw => Action::Withdraw { id, reason: text(flags, "--reason"), report },
        Command::Need => Action::Need { id, paths: all(flags, "--path"), report },
        Command::FailLanding => Action::FailLanding { id, detail: text(flags, "--detail"), report },
        Command::Result => Action::Result {
            id,
            result_id: text(flags, "--result-id"),
            name: text(flags, "--name"),
            outcome: text(flags, "--outcome"),
            revision: text(flags, "--revision"),
            scope: text(flags, "--scope"),
            supersedes: single(flags, "--supersedes"),
            report,
        },
        Command::Evaluate => Action::Evaluate {
            transition: required(flags, "evaluate", "--transition")?,
            parent: required(flags, "evaluate", "--parent")?,
            revision: required(flags, "evaluate", "--revision")?,
            scope: required(flags, "evaluate", "--scope")?,
            policy: required(flags, "evaluate", "--policy")?,
            revision_of: revisions(all(flags, "--revision-of"))?,
            results: single(flags, "--results"),
            order: single(flags, "--order"),
        },
        Command::Correction => Action::Correction {
            input: required(flags, "correction", "--input")?,
        },
        Command::Feature => Action::Feature { parent: id },
        Command::AddDependency => Action::AddDependency {
            consumer: id,
            producer: required(flags, "add-dependency", "--depends-on")?,
            report,
        },
        Command::CleanupPending => Action::CleanupPending,
        Command::CleanupResolved => Action::CleanupResolved { id, report },
        Command::Show => Action::Show { id },
        Command::List => match single(flags, "--set") {
            Some(name) => Action::Set(SetAction::ListSet { name }),
            None => Action::List,
        },
        Command::Failures => Action::Failures,
        Command::SetName => Action::Set(SetAction::SetName {
            name: id,
            members: all(flags, "--member")
                .iter()
                .map(|value| parse_member(value))
                .collect::<Result<_, _>>()?,
            at: report.at,
        }),
        Command::SetEnd => Action::Set(SetAction::SetEnd { name: id, at: report.at }),
    })
}

fn cut_request(id: String, flags: &mut Flags) -> Result<CutRequest, Reply> {
    let partners = flags
        .remove("--partner")
        .map(|texts| texts.iter().map(|text| parse_partner(text)).collect())
        .transpose()?;
    Ok(CutRequest {
        id,
        group: text(flags, "--group"),
        parent: single(flags, "--parent"),
        dependencies: all(flags, "--depends-on"),
        attempt_of: single(flags, "--attempt-of"),
        goal: single(flags, "--goal"),
        done_when: single(flags, "--done-when"),
        declared_paths: all(flags, "--path"),
        partners,
        folder: single(flags, "--folder"),
    })
}

fn outcome(flags: &mut Flags) -> Result<TestOutcome, Reply> {
    match single(flags, "--outcome").as_deref() {
        None | Some("passed") => Ok(TestOutcome::Passed),
        Some("failed") => Ok(TestOutcome::Failed),
        Some(other) => Err(usage_reply(&format!(
            "--outcome is passed or failed, not {other}"
        ))),
    }
}

fn revisions(values: Vec<String>) -> Result<Vec<(String, String)>, Reply> {
    let mut pairs = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for value in &values {
        let (name, revision) = value
            .split_once('=')
            .filter(|(name, revision)| !name.trim().is_empty() && !revision.trim().is_empty())
            .ok_or_else(|| usage_reply(&format!("--revision-of is <name>=<revision>, not {value}")))?;
        if !names.insert(name) {
            return Err(usage_reply(&format!("--revision-of names {name} twice")));
        }
        pairs.push((name.to_owned(), revision.to_owned()));
    }
    Ok(pairs)
}

fn required(flags: &mut Flags, command: &str, name: &str) -> Result<String, Reply> {
    single(flags, name).ok_or_else(|| usage_reply(&format!("{command} requires {name}")))
}

fn single(flags: &mut Flags, name: &str) -> Option<String> {
    flags.remove(name)?.pop()
}

fn text(flags: &mut Flags, name: &str) -> String {
    single(flags, name).unwrap_or_default()
}

fn all(flags: &mut Flags, name: &str) -> Vec<String> {
    flags.remove(name).unwrap_or_default()
}
