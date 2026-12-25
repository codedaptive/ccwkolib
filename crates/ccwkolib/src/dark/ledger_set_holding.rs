use super::{Answer, Ledger, Store};
use crate::sets::{set_holding, LandingSet};

pub fn ledger_set_holding<S: Store>(
    ledger: &mut Ledger<S>,
    group: &str,
) -> Answer<Option<LandingSet>> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    match store.read_sets() {
        Ok(sets) => Answer::Done(set_holding(&sets, group).cloned()),
        Err(error) => Answer::StoreFailed(error),
    }
}
