mod store_contract_support;

use std::io::Read;

use ccwkolib::{ledger_apply, ledger_cut, ledger_need, ledger_set_name, Answer, CutRequest, LandingSet, Report, SetMember, Step, Store, StoreErrorKind};
use store_contract_support::{order, FileHarness, MemoryHarness, StoreUnderTest};

fn request(id: &str) -> CutRequest {
    CutRequest {
        id: id.into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: Some("goal".into()), done_when: Some("done".into()), declared_paths: vec![],
        partners: None, folder: None,
    }
}

fn report() -> Report {
    Report { at: "2026-12-25T00:00:00Z".into(), actor: "tester".into(), evidence: vec![] }
}

fn first_cut_creates_store<H: StoreUnderTest>() {
    for (missing_goal, attempt, rule) in [
        (true, None, "missing-goal-or-done"),
        (false, Some("ghost"), "attempt-unknown"),
    ] {
        let mut harness = H::missing();
        let mut refused = request("order");
        if missing_goal { refused.goal = None; }
        refused.attempt_of = attempt.map(str::to_string);
        let answer = ledger_cut(harness.ledger(), refused, report());
        assert!(matches!(&answer, Answer::Refused(r) if r.rule == rule), "{rule}: {answer:?}");
        assert_eq!(harness.store().exists().unwrap(), H::initially_exists(), "{rule}");
        assert!(harness.residue().is_none(), "{rule}");
        if H::initially_exists() { assert!(harness.store().read_all().unwrap().is_empty()); }
        let answer = ledger_cut(harness.ledger(), request("order"), report());
        let Answer::Done(created) = answer else { panic!("good cut: {answer:?}") };
        assert!(harness.store().exists().unwrap());
        assert_eq!(harness.store().read("order").unwrap(), Some(created));
        if let Some(entries) = harness.residue() {
            assert_eq!(entries, vec![".lock", "order.json"]);
        }
    }
}

fn create_if_missing_makes_store_once<H: StoreUnderTest>() {
    let mut harness = H::missing();
    assert_eq!(harness.store().exists().unwrap(), H::initially_exists());
    harness.store().create_if_missing().unwrap();
    assert!(harness.store().exists().unwrap());
    harness.store().create_if_missing().unwrap();
    assert!(harness.store().read_all().unwrap().is_empty());
    if let Some(entries) = harness.residue() { assert_eq!(entries, vec![".lock"]); }
}

fn bad_id_refused<H: StoreUnderTest>() {
    for id in [".hidden", "a/b", "", &"a".repeat(129), "é"] {
        let mut harness = H::new();
        let cut = ledger_cut(harness.ledger(), request(id), report());
        let apply = ledger_apply(harness.ledger(), id, Step::Join { revision: "r1".into(), set: None }, report());
        let need = ledger_need(harness.ledger(), id, &["src/x.rs".into()], report());
        let write = harness.store().write(&order(id));
        let all = harness.store().read_all();
        let residue = harness.residue();
        assert!(
            matches!(&cut, Answer::Refused(r) if r.rule == "bad-id")
                && matches!(&apply, Answer::Refused(r) if r.rule == "bad-id")
                && matches!(&need, Answer::Refused(r) if r.rule == "bad-id"),
            "id {id:?}: cut={cut:?}, apply={apply:?}, need={need:?}"
        );
        let error = write.unwrap_err();
        assert_eq!(error.kind, StoreErrorKind::Access, "id {id:?}");
        assert!(error.reason.starts_with("bad-id"), "id {id:?}: {}", error.reason);
        assert!(all.unwrap().is_empty(), "id {id:?}");
        if let Some(entries) = residue {
            assert_eq!(entries, vec![".lock"], "id {id:?}");
        }
    }

    let mut harness = H::new();
    harness.plant_unreadable("locked");
    let cut = ledger_cut(harness.ledger(), request(".hidden"), report());
    assert!(matches!(&cut, Answer::Refused(r) if r.rule == "bad-id"), "cut={cut:?}");
    let apply = ledger_apply(harness.ledger(), ".hidden", Step::Join { revision: "r1".into(), set: None }, report());
    assert!(matches!(&apply, Answer::Refused(r) if r.rule == "bad-id"), "apply={apply:?}");
    let need = ledger_need(harness.ledger(), ".hidden", &["src/x.rs".into()], report());
    assert!(matches!(&need, Answer::Refused(r) if r.rule == "bad-id"), "need={need:?}");
}

fn store_read_of_bad_id_is_absent<H: StoreUnderTest>() {
    for id in [".hidden", "a/b", "", &"a".repeat(129), "é"] {
        let mut harness = H::new();
        assert_eq!(harness.store().read(id).unwrap(), None, "id {id:?}");
    }

    let mut read_back = Vec::new();
    for id in [".hidden", "a/b", "", &"a".repeat(129), "é"] {
        let mut harness = H::new();
        harness.store().write(&order("x")).unwrap();
        let mut record: serde_json::Value = serde_json::from_slice(&harness.bytes("x").unwrap()).unwrap();
        record["id"] = id.into();
        harness.plant_bytes(id, &serde_json::to_vec(&record).unwrap());
        if harness.store().read(id).unwrap().is_some() {
            read_back.push(id.to_string());
        }
    }
    assert!(read_back.is_empty(), "planted bad ids read back: {read_back:?}");
}

fn id_case_clash_refused<H: StoreUnderTest>() {
    let mut harness = H::new();
    assert!(matches!(ledger_cut(harness.ledger(), request("wo-1"), report()), Answer::Done(_)));
    let before = harness.bytes("wo-1");
    assert!(before.is_some());
    let clash = ledger_cut(harness.ledger(), request("WO-1"), report());
    assert!(matches!(&clash, Answer::Refused(r) if r.rule == "id-clash"), "{clash:?}");
    let exact = ledger_cut(harness.ledger(), request("wo-1"), report());
    assert!(matches!(&exact, Answer::Refused(r) if r.rule == "record-exists"), "{exact:?}");
    assert_eq!(harness.bytes("wo-1"), before);
    assert_eq!(harness.store().read_all().unwrap().len(), 1);
    if let Some(entries) = harness.residue() {
        assert_eq!(entries, vec![".lock", "wo-1.json"]);
    }
}

fn mismatched_id_file_reads_absent<H: StoreUnderTest>() {
    let mut harness = H::new();
    let original = order("wo-1");
    harness.store().write(&original).unwrap();
    let bytes = harness.bytes("wo-1").unwrap();
    harness.plant_bytes("wo-2", &bytes);
    assert_eq!(harness.store().read("wo-2").unwrap(), None);
    assert_eq!(harness.store().read("wo-1").unwrap(), Some(original));
}

fn write_onto_foreign_record_refused<H: StoreUnderTest>() {
    let mut harness = H::new();
    harness.store().write(&order("wo-1")).unwrap();
    harness.plant_bytes("wo-2", &harness.bytes("wo-1").unwrap());
    let before = harness.bytes("wo-2").unwrap();
    let error = harness.store().write(&order("wo-2")).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.starts_with("foreign-record"), "{}", error.reason);
    assert_eq!(harness.bytes("wo-2"), Some(before));
}

fn write_is_atomic<H: StoreUnderTest>() {
    let mut harness = H::new();
    let first = order("w");
    let mut second = order("w");
    second.goal = "a different goal".into();
    harness.store().write(&first).unwrap();
    let first_bytes = harness.bytes("w").unwrap();
    let reader = harness.open_reader("w");
    harness.store().write(&second).unwrap();
    if let Some(mut reader) = reader {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, first_bytes);
    }
    assert_eq!(harness.store().read("w").unwrap(), Some(second.clone()));
    assert_eq!(harness.store().read_all().unwrap(), vec![second]);
    if let Some(entries) = harness.residue() {
        assert_eq!(entries, vec![".lock", "w.json"]);
    }
}

fn torn_record_is_skipped<H: StoreUnderTest>() {
    let mut harness = H::new();
    let live = order("live");
    harness.store().write(&live).unwrap();
    harness.plant_torn("bad");
    assert_eq!(harness.store().read_all().unwrap(), vec![live]);
}

fn strict_enumeration_fails_on_torn_record<H: StoreUnderTest>() {
    let mut harness = H::new();
    let live = order("live");
    harness.store().write(&live).unwrap();
    assert_eq!(harness.store().read_all_strict().unwrap(), vec![live.clone()]);
    harness.plant_torn("bad");
    assert_eq!(harness.store().read_all_strict().unwrap_err().kind, StoreErrorKind::Torn);
    assert_eq!(harness.store().read_all().unwrap(), vec![live]);
}

fn torn_named_record_raises<H: StoreUnderTest>() {
    let mut harness = H::new();
    harness.plant_torn("bad");
    assert_eq!(harness.store().read("bad").unwrap_err().kind, StoreErrorKind::Torn);
    assert_eq!(harness.store().read("absent").unwrap(), None);
}

fn access_error_is_raised<H: StoreUnderTest>() {
    let mut harness = H::new();
    harness.plant_unreadable("locked");
    assert_eq!(harness.store().read("locked").unwrap_err().kind, StoreErrorKind::Access);
    assert_eq!(harness.store().read_all().unwrap_err().kind, StoreErrorKind::Access);
}

fn failed_transition_keeps_prior_bytes<H: StoreUnderTest>() {
    let mut harness = H::new();
    harness.store().write(&order("w")).unwrap();
    let before = harness.bytes("w").expect("record bytes must exist");
    harness.break_writes();
    let answer = ledger_apply(
        harness.ledger(),
        "w",
        Step::Join { revision: "r1".into(), set: None },
        Report { at: "2026-12-25T00:00:00Z".into(), actor: "tester".into(), evidence: vec![] },
    );
    assert!(matches!(answer, Answer::StoreFailed(_)), "{answer:?}");
    assert_eq!(harness.bytes("w"), Some(before));
}

fn stopped_batch_returns_completed<H: StoreUnderTest>() {
    let mut harness = H::new();
    let a = order("a");
    let b = order("b");
    let c = order("c");
    harness.plant_unreadable("b");
    let stopped = harness.store().write_batch(&[a.clone(), b, c.clone()]).unwrap_err();
    assert_eq!(stopped.completed, vec![a.clone()]);
    assert_eq!(stopped.error.kind, StoreErrorKind::Access);
    assert_eq!(harness.store().read("a").unwrap(), Some(a));
    assert_eq!(harness.store().read("c").unwrap(), None);
}

fn set(name: &str) -> LandingSet {
    LandingSet { name: name.into(), members: vec![], named_at: "2026-01-01T00:00:00Z".into(), squashed: Default::default(), ended_at: None }
}

fn sets_live_apart_from_orders<H: StoreUnderTest>() {
    let mut harness = H::new();
    let order = order("x");
    let set = set("x");
    harness.store().write(&order).unwrap();
    harness.store().write_set(&set).unwrap();
    assert_eq!(harness.store().read("x").unwrap(), Some(order.clone()));
    assert_eq!(harness.store().read_set("x").unwrap(), Some(set.clone()));
    assert_eq!(harness.store().read_all().unwrap(), vec![order]);
    assert_eq!(harness.store().read_sets().unwrap(), vec![set]);
}

fn torn_set_is_skipped_and_raised_by_name<H: StoreUnderTest>() {
    let mut harness = H::new();
    let live = set("live");
    harness.store().write_set(&live).unwrap();
    harness.plant_torn_set("bad");
    assert_eq!(harness.store().read_sets().unwrap(), vec![live]);
    assert_eq!(harness.store().read_set("bad").unwrap_err().kind, StoreErrorKind::Torn);
    assert_eq!(harness.store().read_set("absent").unwrap(), None);
}

fn write_set_onto_foreign_set_refused<H: StoreUnderTest>() {
    let mut harness = H::new();
    harness.store().write_set(&set("pair")).unwrap();
    harness.plant_set_bytes("other", &harness.set_bytes("pair").unwrap());
    let before = harness.set_bytes("other").unwrap();
    let error = harness.store().write_set(&set("other")).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.starts_with("foreign-record"), "{}", error.reason);
    assert_eq!(harness.set_bytes("other"), Some(before));
}

fn failed_set_write_keeps_prior_bytes<H: StoreUnderTest>() {
    let mut harness = H::new();
    let mut set = set("pair");
    harness.store().write_set(&set).unwrap();
    let before = harness.set_bytes("pair").unwrap();
    set.ended_at = Some("2026-01-01T00:00:01Z".into());
    harness.break_writes();
    assert!(harness.store().write_set(&set).is_err());
    assert_eq!(harness.set_bytes("pair"), Some(before));
}

fn bad_set_name_refused_by_store<H: StoreUnderTest>() {
    for name in ["a/b", "", ".hidden", "é"] {
        let mut harness = H::new();
        let error = harness.store().write_set(&set(name)).unwrap_err();
        assert_eq!(error.kind, StoreErrorKind::Access, "name {name:?}");
        assert!(error.reason.starts_with("bad-id"), "name {name:?}: {}", error.reason);
        assert_eq!(harness.store().read_set(name).unwrap(), None, "name {name:?}");
        assert!(harness.store().read_sets().unwrap().is_empty(), "name {name:?}");
    }
}

fn set_name_case_clash_refused<H: StoreUnderTest>() {
    let mut harness = H::new();
    let first = [
        SetMember { group: "app".into(), work_order: "app-1".into(), released_at: None },
        SetMember { group: "web".into(), work_order: "web-1".into(), released_at: None },
    ];
    let second = [
        SetMember { group: "db".into(), work_order: "db-1".into(), released_at: None },
        SetMember { group: "ui".into(), work_order: "ui-1".into(), released_at: None },
    ];
    assert!(matches!(ledger_set_name(harness.ledger(), "pair", &first, "2026-12-25T00:00:00Z"), Answer::Done(_)));
    let before = harness.set_bytes("pair").unwrap();
    let clash = ledger_set_name(harness.ledger(), "PAIR", &second, "2026-12-25T00:00:00Z");
    assert!(matches!(&clash, Answer::Refused(r) if r.rule == "id-clash"), "{clash:?}");
    assert_eq!(harness.set_bytes("pair"), Some(before));
    assert_eq!(harness.store().read_sets().unwrap().len(), 1);
}

macro_rules! contract {
    ($module:ident, $harness:ty) => {
        mod $module {
            use super::*;

            #[test]
            fn first_cut_creates_store() { super::first_cut_creates_store::<$harness>(); }
            #[test]
            fn create_if_missing_makes_store_once() { super::create_if_missing_makes_store_once::<$harness>(); }
            #[test]
            fn bad_id_refused() { super::bad_id_refused::<$harness>(); }
            #[test]
            fn store_read_of_bad_id_is_absent() { super::store_read_of_bad_id_is_absent::<$harness>(); }
            #[test]
            fn id_case_clash_refused() { super::id_case_clash_refused::<$harness>(); }
            #[test]
            fn mismatched_id_file_reads_absent() { super::mismatched_id_file_reads_absent::<$harness>(); }
            #[test]
            fn write_onto_foreign_record_refused() { super::write_onto_foreign_record_refused::<$harness>(); }
            #[test]
            fn write_is_atomic() { super::write_is_atomic::<$harness>(); }
            #[test]
            fn torn_record_is_skipped() { super::torn_record_is_skipped::<$harness>(); }
            #[test]
            fn strict_enumeration_fails_on_torn_record() { super::strict_enumeration_fails_on_torn_record::<$harness>(); }
            #[test]
            fn torn_named_record_raises() { super::torn_named_record_raises::<$harness>(); }
            #[test]
            fn access_error_is_raised() { super::access_error_is_raised::<$harness>(); }
            #[test]
            fn failed_transition_keeps_prior_bytes() { super::failed_transition_keeps_prior_bytes::<$harness>(); }
            #[test]
            fn stopped_batch_returns_completed() { super::stopped_batch_returns_completed::<$harness>(); }
            #[test]
            fn sets_live_apart_from_orders() { super::sets_live_apart_from_orders::<$harness>(); }
            #[test]
            fn torn_set_is_skipped_and_raised_by_name() { super::torn_set_is_skipped_and_raised_by_name::<$harness>(); }
            #[test]
            fn failed_set_write_keeps_prior_bytes() { super::failed_set_write_keeps_prior_bytes::<$harness>(); }
            #[test]
            fn write_set_onto_foreign_set_refused() { super::write_set_onto_foreign_set_refused::<$harness>(); }
            #[test]
            fn bad_set_name_refused_by_store() { super::bad_set_name_refused_by_store::<$harness>(); }
            #[test]
            fn set_name_case_clash_refused() { super::set_name_case_clash_refused::<$harness>(); }
        }
    };
}

contract!(memory, MemoryHarness);
contract!(file, FileHarness);
