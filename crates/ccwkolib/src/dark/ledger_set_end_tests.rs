use crate::dark::{ledger_set_end, ledger_set_name, Answer, Ledger, MemoryStore};
use crate::sets::SetMember;

fn members() -> Vec<SetMember> {
    ["app", "web"].into_iter().map(|group| SetMember { group: group.into(), work_order: "wo1".into(), released_at: None }).collect()
}

#[test]
fn end_set_is_repeatable() {
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert!(matches!(ledger_set_name(&mut ledger, "pair", &members(), "2026-12-25T00:00:00Z"), Answer::Done(_)));
    let first = ledger_set_end(&mut ledger, "pair", "2026-12-25T01:00:00Z");
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    let bytes = store.sets.clone();
    let writes = store.writes;
    assert!(matches!(first, Answer::Done(_)));
    let second = ledger_set_end(&mut ledger, "pair", "2026-12-25T02:00:00Z");
    assert_eq!(first, second);
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    assert_eq!(store.sets, bytes);
    assert_eq!(store.writes, writes);
}

#[test]
fn end_absent_set_creates_nothing() {
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert_eq!(ledger_set_end(&mut ledger, "pair", "2026-12-25T01:00:00Z"), Answer::NotFound);
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert!(store.sets.is_empty());
    assert_eq!(store.writes, 0);
}

#[test]
fn set_end_never_named_not_found() {
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert!(matches!(ledger_set_name(&mut ledger, "pair", &members(), "2026-12-25T00:00:00Z"), Answer::Done(_)));
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    let saved = store.sets.clone();
    assert_eq!(ledger_set_end(&mut ledger, "other", "2026-12-25T01:00:00Z"), Answer::NotFound);
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.sets, saved);
}
