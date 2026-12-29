use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_id, resolve_cleanup, Report, WorkOrder};

pub fn ledger_cleanup_resolved<S: Store>(
    ledger: &mut Ledger<S>,
    id: &str,
    report: Report,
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
            let updated = match resolve_cleanup(&order, report) {
                Ok(updated) => updated,
                Err(refusal) => return Answer::Refused(refusal),
            };
            if updated == order {
                return Answer::Done(order);
            }
            match store.write(&updated) {
                Ok(()) => Answer::Done(updated),
                Err(error) => Answer::StoreFailed(error),
            }
        })
        .unwrap_or_else(Answer::StoreFailed)
}
