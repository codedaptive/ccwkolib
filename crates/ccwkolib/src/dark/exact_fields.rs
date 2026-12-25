use serde_json::Value;

pub(crate) fn exact_fields<'a, const N: usize>(
    value: &'a Value,
    owner: &str,
    keys: [&str; N],
) -> Result<[&'a Value; N], String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("{owner} is not an object"))?;
    if let Some(extra) = object.keys().find(|key| !keys.contains(&key.as_str())) {
        return Err(format!("{owner} has the unknown key {extra:?}"));
    }
    let mut fields = [value; N];
    for (field, key) in fields.iter_mut().zip(keys) {
        *field = object
            .get(key)
            .ok_or_else(|| format!("{owner} lacks the key {key:?}"))?;
    }
    Ok(fields)
}
