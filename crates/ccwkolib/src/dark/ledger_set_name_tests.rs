use crate::dark::{ledger_set, ledger_set_end, ledger_set_name, Answer, Ledger, MemoryStore};
use crate::sets::SetMember;

#[test]
fn replacement_set_kept() {
    let members = |groups: [&str; 2]| groups.map(|group| SetMember { group: group.into(), work_order: "wo1".into(), released_at: None });
    let mut ledger = Ledger::Enabled(MemoryStore::default());
    assert!(matches!(ledger_set_name(&mut ledger, "pair", &members(["app", "web"]), "2026-12-25T00:00:00Z"), Answer::Done(_)));
    assert!(matches!(ledger_set_end(&mut ledger, "pair", "2026-12-25T01:00:00Z"), Answer::Done(_)));
    let replacement = ledger_set_name(&mut ledger, "pair", &members(["app", "db"]), "2026-12-25T02:00:00Z");
    let Answer::Done(set) = replacement else { panic!("replacement not named") };
    assert_eq!(set.named_at, "2026-12-25T02:00:00Z");
    assert_eq!(set.ended_at, None);
    assert_eq!(set.members, members(["app", "db"]));
    assert_eq!(ledger_set(&mut ledger, "pair"), Answer::Done(set));
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.sets.len(), 1);
}
