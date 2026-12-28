use super::{check_new_result, PromotionResult, Refusal, WorkOrder};

pub fn record_result(order: &WorkOrder, result: PromotionResult) -> Result<WorkOrder, Refusal> {
    check_new_result(&order.results, &result)?;
    let mut updated = order.clone();
    updated.results.push(result);
    Ok(updated)
}
