use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_set_members, Answer, Ledger, MemoryRecord, MemoryStore, Store};
use crate::lifecycle::State;
use crate::sets::{LandingSet, SetMember};
use std::slice::from_ref;

fn member(group: &str, work_order: &str) -> SetMember {
    SetMember { group: group.into(), work_order: work_order.into(), released_at: None }
}

fn pair() -> LandingSet {
    LandingSet { name: "pair".into(), members: vec![member("web", "web-1"), member("app", "app-1")],
        named_at: "2026-12-25T00:00:00Z".into(), squashed: Default::default(), ended_at: None }
}

fn with_pair(mut store: MemoryStore) -> Ledger<MemoryStore> {
    store.write_set(&pair()).unwrap();
    Ledger::Enabled(store)
}

#[test]
fn ledger_set_members_pairs_each_member_with_its_record() {
    let web = order("web-1", State::Closed);
    let app = order("app-1", State::Cut);
    let mut torn = store_of(from_ref(&web));
    torn.records.insert("app-1".into(), MemoryRecord::Bytes(b"{".to_vec()));
    let answered = |web_record, app_record| {
        Answer::Done((pair(), vec![(member("web", "web-1"), web_record), (member("app", "app-1"), app_record)]))
    };
    for (label, mut ledger, expected) in [
        ("off", Ledger::Disabled, Answer::Disabled),
        ("never named", Ledger::Enabled(store_of(from_ref(&web))), Answer::NotFound),
        ("both held", with_pair(store_of(&[app.clone(), web.clone()])), answered(Some(web.clone()), Some(app))),
        ("one not cut", with_pair(store_of(from_ref(&web))), answered(Some(web.clone()), None)),
        ("one torn", with_pair(torn), answered(Some(web), None)),
        ("one unreadable", with_pair(unreadable("app-1")), Answer::StoreFailed(fault())),
    ] {
        assert_eq!(ledger_set_members(&mut ledger, "pair"), expected, "{label}");
    }
}
