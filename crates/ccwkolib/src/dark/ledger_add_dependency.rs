use super::{Answer, Ledger, Store};
use crate::lifecycle::{add_dependency, check_id, Report, WorkOrder};

pub fn ledger_add_dependency<S: Store>(
    ledger: &mut Ledger<S>,
    consumer: &str,
    producer: &str,
    report: Report,
) -> Answer<WorkOrder> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_id(consumer).and_then(|()| check_id(producer)) {
        return Answer::Refused(refusal);
    }
    store
        .hold(|store| {
            let orders = store.read_all_strict()?;
            let updated = match add_dependency(&orders, consumer, producer, report) {
                Ok(updated) => updated,
                Err(refusal) if refusal.rule == "not-found" => return Ok(Answer::NotFound),
                Err(refusal) => return Ok(Answer::Refused(refusal)),
            };
            if !orders.contains(&updated) {
                store.write(&updated)?;
            }
            Ok(Answer::Done(updated))
        })
        .flatten()
        .unwrap_or_else(Answer::StoreFailed)
}
