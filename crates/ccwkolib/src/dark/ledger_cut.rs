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
    if let Some(stopped) = prepare_store(store, &request, &report) {
        return stopped;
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

fn prepare_store<S: Store>(
    store: &mut S,
    request: &CutRequest,
    report: &Report,
) -> Option<Answer<WorkOrder>> {
    let existing = match store.exists() {
        Ok(true) => store.read_all(),
        Ok(false) => Ok(Vec::new()),
        Err(error) => Err(error),
    };
    match existing.map(|existing| cut(&existing, request.clone(), report.clone())) {
        Ok(Ok(_)) => store.create_if_missing().err().map(Answer::StoreFailed),
        Ok(Err(refusal)) => Some(Answer::Refused(refusal)),
        Err(error) => Some(Answer::StoreFailed(error)),
    }
}
