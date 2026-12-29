use serde_json::{Map, Value};

use super::{CorrectionDisposition, CorrectionRequest, RejectionEntry};
use crate::promotion::strict_json;

const REQUEST_KEYS: [&str; 6] = [
    "root",
    "submission_id",
    "attempt_of",
    "revision",
    "threshold",
    "history",
];
const ENTRY_KEYS: [&str; 6] = [
    "submission_id",
    "revision",
    "evidence",
    "at",
    "number",
    "disposition",
];

pub fn decode_correction(text: &str) -> Result<CorrectionRequest, String> {
    let value = strict_json(text)?;
    let fields = object(&value, "correction", &REQUEST_KEYS)?;
    let attempt_of = match required(fields, "attempt_of")? {
        Value::Null => None,
        _ => Some(string(fields, "attempt_of")?),
    };
    let history = required(fields, "history")?
        .as_array()
        .ok_or("history is not an array")?;
    Ok(CorrectionRequest {
        root: string(fields, "root")?,
        submission_id: string(fields, "submission_id")?,
        attempt_of,
        revision: string(fields, "revision")?,
        threshold: unsigned(required(fields, "threshold")?, "threshold")?,
        history: history.iter().map(entry).collect::<Result<_, _>>()?,
    })
}

fn entry(value: &Value) -> Result<RejectionEntry, String> {
    let fields = object(value, "a history entry", &ENTRY_KEYS)?;
    Ok(RejectionEntry {
        submission_id: string(fields, "submission_id")?,
        revision: string(fields, "revision")?,
        evidence: required(fields, "evidence")?.clone(),
        at: string(fields, "at")?,
        number: fields
            .get("number")
            .map(|number| unsigned(number, "number"))
            .transpose()?,
        disposition: fields.get("disposition").map(disposition).transpose()?,
    })
}

fn disposition(value: &Value) -> Result<CorrectionDisposition, String> {
    match value.as_str() {
        Some("issue") => Ok(CorrectionDisposition::Issue),
        Some("refer") => Ok(CorrectionDisposition::Refer),
        _ => Err("disposition is not \"issue\" or \"refer\"".into()),
    }
}

fn object<'a>(
    value: &'a Value,
    name: &str,
    known: &[&str],
) -> Result<&'a Map<String, Value>, String> {
    let fields = value
        .as_object()
        .ok_or_else(|| format!("{name} is not an object"))?;
    match fields.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(format!("{name} has the unknown key {key:?}")),
        None => Ok(fields),
    }
}

fn required<'a>(fields: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    fields.get(key).ok_or_else(|| format!("{key} is absent"))
}

fn string(fields: &Map<String, Value>, key: &str) -> Result<String, String> {
    required(fields, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{key} is not a string"))
}

fn unsigned(value: &Value, name: &str) -> Result<u64, String> {
    value
        .as_u64()
        .ok_or_else(|| format!("{name} is not an unsigned integer"))
}
