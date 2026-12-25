use super::{ledger_set_holding, Answer, Ledger, MemoryStore};

#[test]
fn unheld_group_is_a_successful_empty_query() {
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert_eq!(ledger_set_holding(&mut ledger, "web"), Answer::Done(None));
}
