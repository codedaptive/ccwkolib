use super::{Answer, Ledger, Store};
use crate::lifecycle::{cleanup_pending, PendingCleanup};

pub fn ledger_cleanup_pending<S: Store>(ledger: &Ledger<S>) -> Answer<Vec<PendingCleanup>> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    match store.read_all_strict() {
        Ok(orders) => Answer::Done(cleanup_pending(&orders)),
        Err(error) => Answer::StoreFailed(error),
    }
}
