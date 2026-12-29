use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_feature, Answer, Ledger, MemoryRecord, StoreErrorKind};
use crate::lifecycle::State;

#[test]
fn ledger_feature_distinguishes_missing_parent_from_store_faults() {
    let store = store_of(&[order("P", State::Cut)]);
    let mut torn = store.clone();
    torn.records.insert("A".into(), MemoryRecord::Bytes(vec![b'{']));
    let damaged = Ledger::Enabled(torn);
    assert!(matches!(ledger_feature(&damaged, "P"), Answer::StoreFailed(error) if error.kind == StoreErrorKind::Torn));
    assert!(matches!(ledger_feature(&damaged, "bad/id"), Answer::Refused(refusal) if refusal.rule == "bad-id"));
    assert_eq!(ledger_feature(&Ledger::Enabled(unreadable("P")), "P"), Answer::StoreFailed(fault()));
    assert_eq!(ledger_feature(&Ledger::Enabled(store), "absent"), Answer::NotFound);
}
