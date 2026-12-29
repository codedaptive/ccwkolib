use super::ledger_read_tests::unreadable;
use super::{ledger_cleanup_pending, Answer, Ledger, MemoryRecord, MemoryStore, StoreErrorKind};

#[test]
fn ledger_cleanup_pending_never_reports_a_partial_scan_as_empty() {
    let mut torn = MemoryStore::default();
    torn.records.insert("A".into(), MemoryRecord::Bytes(vec![b'{']));
    for (store, kind) in [(torn, StoreErrorKind::Torn), (unreadable("A"), StoreErrorKind::Access)] {
        let answer = ledger_cleanup_pending(&Ledger::Enabled(store));
        assert!(matches!(answer, Answer::StoreFailed(error) if error.kind == kind), "{kind:?}");
    }
}
