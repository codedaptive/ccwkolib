use super::Refusal;

pub(crate) fn check_id(id: &str) -> Result<(), Refusal> {
    let reason = if id.is_empty() {
        "the id is empty"
    } else if id.chars().count() > 128 {
        "the id is longer than 128 characters"
    } else if id.starts_with('.') {
        "the id starts with \".\""
    } else if !id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) {
        "the id holds a character other than an ASCII letter, digit, \".\", \"_\" or \"-\""
    } else {
        return Ok(());
    };
    Err(Refusal {
        rule: "bad-id".into(),
        reason: reason.into(),
    })
}
