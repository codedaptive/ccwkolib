use crate::{usage_reply, Reply};
use std::fs;

pub(crate) fn read_text(flag: &str, path: &str) -> Result<String, Reply> {
    fs::read_to_string(path)
        .map_err(|error| usage_reply(&format!("cannot read {flag} {path}: {error}")))
}
