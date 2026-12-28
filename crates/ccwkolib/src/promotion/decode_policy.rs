use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::{strict_json, Policy, TransitionPolicy};
use crate::lifecycle::Refusal;

pub fn decode_policy(text: &str) -> Result<Policy, Refusal> {
    read_policy(text).map_err(|reason| Refusal {
        rule: "bad-policy".into(),
        reason,
    })
}

fn read_policy(text: &str) -> Result<Policy, String> {
    let value = strict_json(text)?;
    let fields = known_fields(&value, "policy", &["transitions", "reporters"])?;
    let transitions = required(fields, "policy", "transitions")?;
    let reporters = fields
        .get("reporters")
        .map(|value| read_entries(value, "reporters", read_texts))
        .transpose()?;
    Ok(Policy {
        transitions: read_entries(transitions, "transitions", read_transition)?,
        reporters: reporters.unwrap_or_default(),
    })
}

fn read_transition(value: &Value, path: &str) -> Result<TransitionPolicy, String> {
    let fields = known_fields(value, path, &["default", "parents"])?;
    let default = required(fields, path, "default")?;
    let parents = fields
        .get("parents")
        .map(|value| read_parents(value, &format!("{path}.parents")))
        .transpose()?;
    Ok(TransitionPolicy {
        default: read_items(default, &format!("{path}.default"))?,
        parents: parents.unwrap_or_default(),
    })
}

fn read_parents(value: &Value, path: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let parents = read_entries(value, path, read_items)?;
    match parents.keys().find(|key| key.trim().is_empty()) {
        Some(key) => Err(format!("{path} has the blank key {key:?}")),
        None => Ok(parents),
    }
}

fn read_items(value: &Value, path: &str) -> Result<Vec<String>, String> {
    let items = read_texts(value, path)?;
    let has_empty_name = |item: &String| item.split('|').any(|name| name.trim().is_empty());
    match items.iter().position(has_empty_name) {
        Some(index) => Err(format!(
            "{path}[{index}] has an empty alternative: {:?}",
            items[index]
        )),
        None => Ok(items),
    }
}

fn read_texts(value: &Value, path: &str) -> Result<Vec<String>, String> {
    let entries = value
        .as_array()
        .ok_or_else(|| format!("{path} is not an array"))?;
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| match entry.as_str() {
            None => Err(format!("{path}[{index}] is not a string")),
            Some(text) if text.trim().is_empty() => Err(format!("{path}[{index}] is blank")),
            Some(text) => Ok(text.to_string()),
        })
        .collect()
}

fn read_entries<T>(
    value: &Value,
    path: &str,
    read: impl Fn(&Value, &str) -> Result<T, String>,
) -> Result<BTreeMap<String, T>, String> {
    object(value, path)?
        .iter()
        .map(|(key, entry)| Ok((key.clone(), read(entry, &format!("{path}.{key}"))?)))
        .collect()
}

fn known_fields<'a>(
    value: &'a Value,
    path: &str,
    known: &[&str],
) -> Result<&'a Map<String, Value>, String> {
    let fields = object(value, path)?;
    match fields.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(format!("{path} has the unknown key {key:?}")),
        None => Ok(fields),
    }
}

fn required<'a>(
    fields: &'a Map<String, Value>,
    path: &str,
    key: &str,
) -> Result<&'a Value, String> {
    fields
        .get(key)
        .ok_or_else(|| format!("{path} has no {key:?}"))
}

fn object<'a>(value: &'a Value, path: &str) -> Result<&'a Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{path} is not an object"))
}
