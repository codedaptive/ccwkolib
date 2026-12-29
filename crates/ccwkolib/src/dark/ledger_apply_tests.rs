use crate::dark::{ledger_apply, ledger_set, ledger_set_end, ledger_set_name, Answer, Ledger, MemoryRecord, MemoryStore, Store, StoreError, StoreErrorKind};
use crate::lifecycle::{Partner, Removal, Report, State, Step, WorkOrder};
use crate::sets::SetMember;

const TIMES: [&str; 3] = ["2026-12-25T01:00:00Z", "2026-12-25T02:00:00Z", "2026-12-25T03:00:00Z"];

fn order(id: &str, group: &str, state: State) -> WorkOrder {
    WorkOrder { id: id.into(), group: group.into(), parent: None, dependencies: vec![], attempt_of: None, goal: "g".into(), done_when: "d".into(), declared_paths: vec![], needs: vec![], partners: vec![], folder: None, state, history: vec![], evidence: vec![], results: vec![] }
}

fn report(at: &str) -> Report {
    Report { at: at.into(), actor: "actor".into(), evidence: vec![] }
}

fn setup(groups: &[&str]) -> Ledger<MemoryStore> {
    setup_with_state(groups, State::Pushed)
}

fn setup_with_state(groups: &[&str], state: State) -> Ledger<MemoryStore> {
    let mut store = MemoryStore::default();
    for group in groups { store.write(&order(group, group, state)).unwrap(); }
    let mut ledger = Ledger::Enabled(store);
    let members: Vec<_> = groups.iter().map(|group| SetMember { group: (*group).into(), work_order: (*group).into(), released_at: None }).collect();
    assert!(matches!(ledger_set_name(&mut ledger, "pair", &members, "2026-12-25T00:00:00Z"), Answer::Done(_)));
    ledger
}

fn close(ledger: &mut Ledger<MemoryStore>, id: &str, at: &str) -> Answer<WorkOrder> {
    ledger_apply(ledger, id, Step::Close { removal: Removal::Removed }, report(at))
}

#[test]
fn member_released_at_close() {
    let mut ledger = setup(&["app", "web"]);
    assert!(matches!(close(&mut ledger, "app", TIMES[0]), Answer::Done(_)));
    let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
    assert_eq!(set.members[0].released_at.as_deref(), Some("2026-12-25T01:00:00Z"));
    assert_eq!(set.members[1].released_at, None);
    assert_eq!(set.ended_at, None);
}

#[test]
fn set_ends_at_last_close() {
    let mut ledger = setup(&["app", "web"]);
    assert!(matches!(close(&mut ledger, "app", TIMES[0]), Answer::Done(_)));
    assert!(matches!(close(&mut ledger, "web", TIMES[1]), Answer::Done(_)));
    let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
    assert_eq!(set.ended_at.as_deref(), Some("2026-12-25T02:00:00Z"));
}

#[test]
fn close_releases_member_and_ends_set_at_last() {
    let mut ledger = setup(&["app", "web", "db"]);
    for (group, at, expected, ended) in [
        ("app", TIMES[0], [Some(TIMES[0]), None, None], None),
        ("web", TIMES[1], [Some(TIMES[0]), Some(TIMES[1]), None], None),
        ("db", TIMES[2], [Some(TIMES[0]), Some(TIMES[1]), Some(TIMES[2])], Some(TIMES[2])),
    ] {
        assert!(matches!(close(&mut ledger, group, at), Answer::Done(_)));
        let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
        assert_eq!(set.members.iter().map(|m| m.released_at.as_deref()).collect::<Vec<_>>(), expected, "{group}");
        assert_eq!(set.ended_at.as_deref(), ended, "{group}");
    }
}

#[test]
fn withdraw_releases_member_and_ends_set_at_last() {
    for state in [State::Cut, State::Joined] {
        let mut ledger = setup_with_state(&["app", "web", "db"], state);
        for (group, at, expected, ended) in [
            ("app", TIMES[0], [Some(TIMES[0]), None, None], None),
            ("web", TIMES[1], [Some(TIMES[0]), Some(TIMES[1]), None], None),
            ("db", TIMES[2], [Some(TIMES[0]), Some(TIMES[1]), Some(TIMES[2])], Some(TIMES[2])),
        ] {
            assert!(matches!(ledger_apply(&mut ledger, group, Step::Withdraw { reason: "r".into() }, report(at)), Answer::Done(_)), "{state:?} {group}");
            let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
            assert_eq!(set.members.iter().map(|m| m.released_at.as_deref()).collect::<Vec<_>>(), expected, "{state:?} {group}");
            assert_eq!(set.ended_at.as_deref(), ended, "{state:?} {group}");
        }
    }
}

#[test]
fn retried_close_completes_missing_release() {
    let mut ledger = setup(&["app", "web"]);
    assert!(matches!(close(&mut ledger, "app", TIMES[0]), Answer::Done(_)));
    let Ledger::Enabled(store) = &mut ledger else { panic!("disabled") };
    let closed = order("web", "web", State::Closed);
    store.write(&closed).unwrap();
    let bytes = store.records["web"].clone();
    assert_eq!(close(&mut ledger, "web", TIMES[1]), Answer::Done(closed));
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    assert_eq!(store.records["web"], bytes);
    let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
    assert_eq!(set.members[1].released_at.as_deref(), Some("2026-12-25T02:00:00Z"));
    assert_eq!(set.ended_at.as_deref(), Some("2026-12-25T02:00:00Z"));
}

#[test]
fn retried_withdraw_completes_missing_release() {
    let mut ledger = setup_with_state(&["app", "web"], State::Cut);
    assert!(matches!(ledger_apply(&mut ledger, "app", Step::Withdraw { reason: "superseded".into() }, report(TIMES[0])), Answer::Done(_)));
    let Ledger::Enabled(store) = &mut ledger else { panic!("disabled") };
    let withdrawn = order("web", "web", State::Withdrawn);
    store.write(&withdrawn).unwrap();
    let bytes = store.records["web"].clone();
    assert_eq!(ledger_apply(&mut ledger, "web", Step::Withdraw { reason: "superseded".into() }, report(TIMES[1])), Answer::Done(withdrawn));
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    assert_eq!(store.records["web"], bytes);
    let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
    assert_eq!(set.members[1].released_at.as_deref(), Some("2026-12-25T02:00:00Z"));
    assert_eq!(set.ended_at.as_deref(), Some("2026-12-25T02:00:00Z"));
}

#[test]
fn ended_set_never_has_open_member() {
    for permutation in [["app", "web", "db"], ["app", "db", "web"], ["web", "app", "db"], ["web", "db", "app"], ["db", "app", "web"], ["db", "web", "app"]] {
        let mut ledger = setup(&["app", "web", "db"]);
        for (group, at) in permutation.into_iter().zip(TIMES) {
            assert!(matches!(close(&mut ledger, group, at), Answer::Done(_)));
            let Answer::Done(set) = ledger_set(&mut ledger, "pair") else { panic!("set missing") };
            assert!(set.ended_at.is_none() || set.members.iter().all(|m| m.released_at.is_some()), "{permutation:?} {group}");
        }
    }
}

#[test]
fn join_preserves_resolved_partner_order() {
    let mut store = MemoryStore::default();
    let mut input = order("wo1", "web", State::Cut);
    input.partners = vec![Partner { group: "app".into(), work_order: Some("wo2".into()), observed_revision: "a".into() }, Partner { group: "db".into(), work_order: None, observed_revision: "d".into() }];
    store.write(&input).unwrap();
    let mut partner = order("wo2", "app", State::Closed);
    partner.attempt_of = Some("wo1".into());
    store.write(&partner).unwrap();
    let mut ledger = Ledger::Enabled(store);
    let members: Vec<_> = ["web", "app", "db"].into_iter().map(|group| SetMember { group: group.into(), work_order: "wo1".into(), released_at: None }).collect();
    assert!(matches!(ledger_set_name(&mut ledger, "set1", &members, "2026-12-25T00:00:00Z"), Answer::Done(_)));
    let Answer::Done(_) = ledger_apply(&mut ledger, "wo1", Step::Join { revision: "r".into(), set: Some("set1".into()) }, report(TIMES[0])) else { panic!("join refused") };
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    let saved = store.read("wo1").unwrap().unwrap();
    assert_eq!(saved.partners, vec![Partner { group: "app".into(), work_order: Some("wo2".into()), observed_revision: "a".into() }, Partner { group: "db".into(), work_order: None, observed_revision: "d".into() }]);
}

#[test]
fn join_partner_retry_of_retry_accepted() {
    let mut store = MemoryStore::default();
    let mut input = order("web1", "web", State::Cut);
    input.partners = vec![Partner { group: "app".into(), work_order: Some("wo3".into()), observed_revision: "a".into() }];
    store.write(&input).unwrap();
    for (id, predecessor) in [("wo2", "wo1"), ("wo3", "wo2")] {
        let mut retry = order(id, "app", State::Closed);
        retry.attempt_of = Some(predecessor.into());
        store.write(&retry).unwrap();
    }
    let mut ledger = Ledger::Enabled(store);
    let members = [SetMember { group: "web".into(), work_order: "web1".into(), released_at: None }, SetMember { group: "app".into(), work_order: "wo1".into(), released_at: None }];
    assert!(matches!(ledger_set_name(&mut ledger, "set1", &members, "2026-12-25T00:00:00Z"), Answer::Done(_)));
    assert!(matches!(ledger_apply(&mut ledger, "web1", Step::Join { revision: "r".into(), set: Some("set1".into()) }, report(TIMES[0])), Answer::Done(_)));
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.read("web1").unwrap().unwrap().partners, input.partners);
}

#[test]
fn join_reads_no_partner_record_it_does_not_need() {
    for (case, partner_order, named) in [("no set named", "wo2", None), ("member's own order", "wo1", Some("set1"))] {
        let mut store = MemoryStore::default();
        let mut input = order("web1", "web", State::Cut);
        input.partners = vec![Partner { group: "app".into(), work_order: Some(partner_order.into()), observed_revision: "a".into() }];
        store.write(&input).unwrap();
        store.records.insert(partner_order.into(), MemoryRecord::Unreadable(StoreError { kind: StoreErrorKind::Access, reason: "unreadable".into() }));
        let mut ledger = Ledger::Enabled(store);
        if named.is_some() {
            let members = [SetMember { group: "web".into(), work_order: "web1".into(), released_at: None }, SetMember { group: "app".into(), work_order: "wo1".into(), released_at: None }];
            assert!(matches!(ledger_set_name(&mut ledger, "set1", &members, "2026-12-25T00:00:00Z"), Answer::Done(_)));
        }
        let answer = ledger_apply(&mut ledger, "web1", Step::Join { revision: "r".into(), set: named.map(str::to_owned) }, report(TIMES[0]));
        assert!(matches!(answer, Answer::Done(_)), "{case}: {answer:?}");
    }
}

#[test]
fn join_refused_by_set_leaves_record() {
    let mut store = MemoryStore::default();
    store.write(&order("wo1", "web", State::Cut)).unwrap();
    let mut ledger = Ledger::Enabled(store);
    let members: Vec<_> = ["web", "app"].into_iter().map(|group| SetMember { group: group.into(), work_order: "wo1".into(), released_at: None }).collect();
    assert!(matches!(ledger_set_name(&mut ledger, "set1", &members, "2026-12-25T00:00:00Z"), Answer::Done(_)));
    assert!(matches!(ledger_set_end(&mut ledger, "set1", TIMES[0]), Answer::Done(_)));
    let Ledger::Enabled(store) = &ledger else { panic!("disabled") };
    let bytes = store.records["wo1"].clone();
    let Answer::Refused(refusal) = ledger_apply(&mut ledger, "wo1", Step::Join { revision: "r".into(), set: Some("set1".into()) }, report(TIMES[1])) else { panic!("join not refused") };
    assert_eq!(refusal.rule, "set-ended");
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    assert_eq!(store.records["wo1"], bytes);
}
