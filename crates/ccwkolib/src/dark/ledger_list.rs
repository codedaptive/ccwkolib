use super::{Answer, Ledger, Store};
use crate::lifecycle::{open_orders, OpenOrder};

pub fn ledger_list<S: Store>(ledger: &Ledger<S>) -> Answer<Vec<OpenOrder>> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    match store.read_all() {
        Ok(orders) => Answer::Done(open_orders(&orders)),
        Err(error) => Answer::StoreFailed(error),
    }
}
