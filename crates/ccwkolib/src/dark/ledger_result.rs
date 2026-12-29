use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_id, record_result, PromotionResult, WorkOrder};

pub fn ledger_result<S: Store>(
    ledger: &mut Ledger<S>,
    id: &str,
    result: PromotionResult,
) -> Answer<WorkOrder> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_id(id) {
        return Answer::Refused(refusal);
    }
    store
        .hold(|store| {
            let order = match store.read(id) {
                Ok(Some(order)) => order,
                Ok(None) => return Answer::NotFound,
                Err(error) => return Answer::StoreFailed(error),
            };
            let updated = match record_result(&order, result) {
                Ok(updated) => updated,
                Err(refusal) => return Answer::Refused(refusal),
            };
            if updated.results.len() == order.results.len() {
                return Answer::Done(updated);
            }
            match store.write(&updated) {
                Ok(()) => Answer::Done(updated),
                Err(error) => Answer::StoreFailed(error),
            }
        })
        .unwrap_or_else(Answer::StoreFailed)
}
