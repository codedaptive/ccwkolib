use super::{ledger_set, Answer, Ledger, MemoryStore};

#[test]
fn never_named_set_is_not_found() {
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert_eq!(ledger_set(&mut ledger, "pair"), Answer::NotFound);
}
