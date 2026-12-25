use super::{ledger_set, Answer, Ledger, Store, StoreErrorKind};
use crate::lifecycle::WorkOrder;
use crate::sets::{LandingSet, SetMember};

type MemberRecords = Vec<(SetMember, Option<WorkOrder>)>;

pub fn ledger_set_members<S: Store>(
    ledger: &mut Ledger<S>,
    name: &str,
) -> Answer<(LandingSet, MemberRecords)> {
    let set = match ledger_set(ledger, name) {
        Answer::Done(set) => set,
        Answer::Disabled => return Answer::Disabled,
        Answer::Refused(refusal) => return Answer::Refused(refusal),
        Answer::NotFound => return Answer::NotFound,
        Answer::StoreFailed(error) => return Answer::StoreFailed(error),
    };
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    let mut members = Vec::new();
    for member in &set.members {
        let record = match store.read(&member.work_order) {
            Ok(record) => record,
            Err(error) if error.kind == StoreErrorKind::Torn => None,
            Err(error) => return Answer::StoreFailed(error),
        };
        members.push((member.clone(), record));
    }
    Answer::Done((set, members))
}
