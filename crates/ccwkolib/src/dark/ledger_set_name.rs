use super::{Answer, Ledger, Store};
use crate::sets::{name_set, LandingSet, SetMember};

pub fn ledger_set_name<S: Store>(
    ledger: &mut Ledger<S>,
    name: &str,
    members: &[SetMember],
    at: &str,
) -> Answer<LandingSet> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    store
        .hold(|store| {
            let set = match name_set(&store.read_sets()?, name, members, at) {
                Ok(set) => set,
                Err(refusal) => return Ok(Answer::Refused(refusal)),
            };
            store.write_set(&set)?;
            Ok(Answer::Done(set))
        })
        .flatten()
        .unwrap_or_else(Answer::StoreFailed)
}
