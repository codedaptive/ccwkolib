use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_cut_request, cut, CutRequest, Report, WorkOrder};

pub fn ledger_cut<S: Store>(
    ledger: &mut Ledger<S>,
    request: CutRequest,
    report: Report,
) -> Answer<WorkOrder> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_cut_request(&request, &report) {
        return Answer::Refused(refusal);
    }
    store
        .hold(|store| {
            let existing = match store.read_all() {
                Ok(existing) => existing,
                Err(error) => return Answer::StoreFailed(error),
            };
            if let Err(error) = store.read(&request.id) {
                return Answer::StoreFailed(error);
            }
            match cut(&existing, request, report) {
                Ok(order) => match store.write(&order) {
                    Ok(()) => Answer::Done(order),
                    Err(error) => Answer::StoreFailed(error),
                },
                Err(refusal) => Answer::Refused(refusal),
            }
        })
        .unwrap_or_else(Answer::StoreFailed)
}
