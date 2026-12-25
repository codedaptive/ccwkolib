use super::{Answer, Ledger, Store};
use crate::sets::{end_set, LandingSet};

pub fn ledger_set_end<S: Store>(ledger: &mut Ledger<S>, name: &str, at: &str) -> Answer<LandingSet> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    store
        .hold(|store| {
            let Some(set) = store.read_set(name)? else {
                return Ok(Answer::NotFound);
            };
            let ended = match end_set(&set, at) {
                Ok(ended) => ended,
                Err(refusal) => return Ok(Answer::Refused(refusal)),
            };
            if ended != set {
                store.write_set(&ended)?;
            }
            Ok(Answer::Done(ended))
        })
        .flatten()
        .unwrap_or_else(Answer::StoreFailed)
}
