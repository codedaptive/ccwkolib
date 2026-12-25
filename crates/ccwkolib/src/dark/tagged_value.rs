use serde_json::Value;

pub(crate) fn tagged_value<'a>(
    value: &'a Value,
    owner: &str,
) -> Result<(&'a str, &'a Value), String> {
    let mut entries = value.as_object().into_iter().flatten();
    match (entries.next(), entries.next()) {
        (Some((tag, body)), None) => Ok((tag, body)),
        _ => Err(format!("{owner} has the unknown value {value}")),
    }
}
