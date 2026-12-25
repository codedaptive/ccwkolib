use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_id, Report, WorkOrder};
use crate::scope::add_needs;

pub fn ledger_need<S: Store>(
    ledger: &mut Ledger<S>,
    id: &str,
    paths: &[String],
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
            match add_needs(&order, paths, &report) {
                Ok(updated) => match store.write(&updated) {
                    Ok(()) => Answer::Done(updated),
                    Err(error) => Answer::StoreFailed(error),
                },
                Err(refusal) => Answer::Refused(refusal),
            }
        })
        .unwrap_or_else(Answer::StoreFailed)
}
