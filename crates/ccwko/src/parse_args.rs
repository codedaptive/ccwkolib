use crate::build_action::build_action;
use crate::collect_words::collect_words;
use crate::command::Command;
use crate::command_from_name::command_from_name;
use crate::{usage_reply, Invocation, Reply};

pub fn parse_args(args: &[String]) -> Result<Invocation, Reply> {
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| usage_reply("no command is given"))?;
    let command = command_from_name(name)
        .ok_or_else(|| usage_reply(&format!("unknown command {name}")))?;
    let mut words = collect_words(command, rest)?;
    let id = take_id(command, name, words.positionals)?;
    let store = words.flags.remove("--store").map(|values| values.concat());
    words.flags.remove("--json");
    let action = build_action(command, id, &mut words.flags)?;
    Ok(Invocation { store, action })
}

fn take_id(command: Command, name: &str, mut positionals: Vec<String>) -> Result<String, Reply> {
    let expected = usize::from(!matches!(
        command,
        Command::List | Command::Failures | Command::Evaluate | Command::Correction | Command::CleanupPending
    ));
    if positionals.len() != expected {
        return Err(usage_reply(&format!(
            "{name} takes {expected} id, {} given",
            positionals.len()
        )));
    }
    Ok(positionals.pop().unwrap_or_default())
}
