use crate::command::Command;
use crate::flag_kind::FlagKind;
use crate::words::Words;
use crate::{usage_reply, Reply};

pub(crate) fn collect_words(command: Command, args: &[String]) -> Result<Words, Reply> {
    let mut words = Words::default();
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        if !word.starts_with("--") {
            words.positionals.push(word.clone());
            continue;
        }
        let kind = FlagKind::of(command, word)
            .ok_or_else(|| usage_reply(&format!("this command does not take {word}")))?;
        if kind == FlagKind::Single && words.flags.contains_key(word) {
            return Err(usage_reply(&format!("{word} is given twice")));
        }
        let values = words.flags.entry(word.clone()).or_default();
        if kind != FlagKind::Bare {
            let value = rest
                .next()
                .filter(|value| FlagKind::of(command, value).is_none())
                .ok_or_else(|| usage_reply(&format!("{word} needs a value")))?;
            values.push(value.clone());
        }
    }
    Ok(words)
}
