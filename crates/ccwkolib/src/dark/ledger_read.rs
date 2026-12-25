use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_id, WorkOrder};

pub fn ledger_read<S: Store>(ledger: &Ledger<S>, id: &str) -> Answer<WorkOrder> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_id(id) {
        return Answer::Refused(refusal);
    }
    match store.read(id) {
        Ok(Some(order)) => Answer::Done(order),
        Ok(None) => Answer::NotFound,
        Err(error) => Answer::StoreFailed(error),
    }
}
