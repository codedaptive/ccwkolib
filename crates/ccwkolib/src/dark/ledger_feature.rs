use super::{Answer, Ledger, Store};
use crate::lifecycle::{check_id, feature_status, FeatureReport};

pub fn ledger_feature<S: Store>(ledger: &Ledger<S>, parent: &str) -> Answer<FeatureReport> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_id(parent) {
        return Answer::Refused(refusal);
    }
    let orders = match store.read_all_strict() {
        Ok(orders) => orders,
        Err(error) => return Answer::StoreFailed(error),
    };
    match feature_status(&orders, parent) {
        Ok(report) => Answer::Done(report),
        Err(refusal) if refusal.rule == "not-found" => Answer::NotFound,
        Err(refusal) => Answer::Refused(refusal),
    }
}
