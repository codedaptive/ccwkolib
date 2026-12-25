use super::{Answer, Ledger, Store};
use crate::sets::LandingSet;

pub fn ledger_set<S: Store>(ledger: &mut Ledger<S>, name: &str) -> Answer<LandingSet> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    match store.read_set(name) {
        Ok(Some(set)) => Answer::Done(set),
        Ok(None) => Answer::NotFound,
        Err(error) => Answer::StoreFailed(error),
    }
}
