use crate::lifecycle::{check_new_result, PromotionResult, Refusal};

pub fn combine_results(
    stored: &[PromotionResult],
    given: Vec<PromotionResult>,
) -> Result<Vec<PromotionResult>, Refusal> {
    let mut combined = stored.to_vec();
    for result in given {
        check_new_result(&combined, &result)?;
        combined.push(result);
    }
    Ok(combined)
}
