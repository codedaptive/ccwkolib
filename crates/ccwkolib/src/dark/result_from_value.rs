use super::text_from_value::text_from_value;
use super::texts_from_value::texts_from_value;
use crate::lifecycle::{parse_result_outcome, PromotionResult, Refusal};
use serde_json::Value;

const KEYS: [&str; 9] = [
    "id",
    "name",
    "outcome",
    "revision",
    "scope",
    "at",
    "actor",
    "evidence",
    "supersedes",
];

pub(crate) fn result_from_value(value: &Value) -> Result<PromotionResult, Refusal> {
    let object = value
        .as_object()
        .ok_or_else(|| bad_results("a result is not an object".into()))?;
    if let Some(extra) = object.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(bad_results(format!("a result has the unknown key {extra:?}")));
    }
    let optional_text = |key: &str| {
        object
            .get(key)
            .map(|field| text_from_value(field, key))
            .transpose()
            .map_err(bad_results)
    };
    let text = |key: &str| optional_text(key).map(Option::unwrap_or_default);
    Ok(PromotionResult {
        id: text("id")?,
        name: text("name")?,
        revision: text("revision")?,
        scope: text("scope")?,
        at: text("at")?,
        actor: text("actor")?,
        evidence: object
            .get("evidence")
            .map(|field| texts_from_value(field, "evidence"))
            .transpose()
            .map_err(bad_results)?
            .unwrap_or_default(),
        supersedes: optional_text("supersedes")?,
        outcome: parse_result_outcome(&text("outcome")?)?,
    })
}

fn bad_results(reason: String) -> Refusal {
    Refusal {
        rule: "bad-results".into(),
        reason,
    }
}
