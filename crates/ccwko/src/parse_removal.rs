use crate::{usage_reply, Reply};
use ccwkolib::Removal;
use std::collections::BTreeMap;

pub(crate) fn parse_removal(flags: &mut BTreeMap<String, Vec<String>>) -> Result<Removal, Reply> {
    let forms = (
        flags.remove("--removed"),
        flags.remove("--kept"),
        flags.remove("--clean-failed"),
    );
    match forms {
        (Some(_), None, None) => Ok(Removal::Removed),
        (None, Some(entries), None) => Ok(Removal::Kept(entries)),
        (None, None, Some(errors)) => Ok(Removal::Failed { error: errors.concat() }),
        _ => Err(usage_reply(
            "close takes exactly one of --removed, --kept or --clean-failed",
        )),
    }
}
