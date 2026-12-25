use super::Refusal;

pub(crate) fn check_id(id: &str) -> Result<(), Refusal> {
    let reason = if id.is_empty() {
        "the id is empty"
    } else if id.contains(['/', '\\', '\0', '\n', '\r']) {
        "the id holds a path separator, a NUL or a line break"
    } else if id.contains("..") {
        "the id holds \"..\""
    } else {
        return Ok(());
    };
    Err(Refusal {
        rule: "bad-id".into(),
        reason: reason.into(),
    })
}
