use super::{check_new_result, PromotionResult, Refusal, WorkOrder};

pub fn record_result(order: &WorkOrder, result: PromotionResult) -> Result<WorkOrder, Refusal> {
    if let Err(refusal) = check_new_result(&order.results, &result) {
        if refusal.rule == "result-exists" && order.results.contains(&result) {
            return Ok(order.clone());
        }
        return Err(refusal);
    }
    let mut updated = order.clone();
    updated.results.push(result);
    Ok(updated)
}
