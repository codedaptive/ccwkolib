use super::result_from_value::result_from_value;
use crate::lifecycle::{PromotionResult, Refusal};
use crate::promotion::strict_json;

pub fn decode_results(text: &str) -> Result<Vec<PromotionResult>, Refusal> {
    let bad_results = |reason| Refusal { rule: "bad-results".into(), reason };
    let value = strict_json(text).map_err(bad_results)?;
    let results = value
        .as_array()
        .ok_or_else(|| bad_results("results is not an array".into()))?;
    results.iter().map(result_from_value).collect()
}
