use super::{Answer, Ledger, Store};
use crate::lifecycle::{open_failures, WorkOrder};

pub fn ledger_failures<S: Store>(ledger: &Ledger<S>) -> Answer<Vec<WorkOrder>> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    match store.read_all() {
        Ok(orders) => Answer::Done(open_failures(&orders)),
        Err(error) => Answer::StoreFailed(error),
    }
}
