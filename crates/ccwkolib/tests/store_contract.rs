mod store_contract_support;

use std::io::Read;

use ccwkolib::{ledger_apply, ledger_cut, ledger_need, Answer, CutRequest, Report, Step, Store, StoreErrorKind};
use store_contract_support::{order, FileHarness, MemoryHarness, StoreUnderTest};

fn request(id: &str) -> CutRequest {
    CutRequest {
        id: id.into(), group: "lib".into(), parent: None, attempt_of: None,
        goal: Some("goal".into()), done_when: Some("done".into()), declared_paths: vec![],
        partners: None, folder: None,
    }
}

fn report() -> Report {
    Report { at: "2026-12-25T00:00:00Z".into(), actor: "tester".into(), evidence: vec![] }
}

fn bad_id_refused<H: StoreUnderTest>() {
    for id in [".hidden", "a/b", "", &"a".repeat(129), "é"] {
        let mut harness = H::new();
        let cut = ledger_cut(harness.ledger(), request(id), report());
        let apply = ledger_apply(harness.ledger(), id, Step::Join { revision: "r1".into() }, report());
        let need = ledger_need(harness.ledger(), id, &["src/x.rs".into()], report());
        let read = harness.store().read(id);
        let write = harness.store().write(&order(id));
        let all = harness.store().read_all();
        let residue = harness.residue();
        assert!(
            matches!(&cut, Answer::Refused(r) if r.rule == "bad-id")
                && matches!(&apply, Answer::Refused(r) if r.rule == "bad-id")
                && matches!(&need, Answer::Refused(r) if r.rule == "bad-id"),
            "id {id:?}: cut={cut:?}, apply={apply:?}, need={need:?}"
        );
        assert_eq!(read.unwrap(), None, "id {id:?}");
        let error = write.unwrap_err();
        assert_eq!(error.kind, StoreErrorKind::Access, "id {id:?}");
        assert!(error.reason.starts_with("bad-id"), "id {id:?}: {}", error.reason);
        assert!(all.unwrap().is_empty(), "id {id:?}");
        if let Some(entries) = residue {
            assert_eq!(entries, vec![".lock"], "id {id:?}");
        }
    }

    for id in [".hidden", &"a".repeat(129), "é"] {
        let mut harness = H::new();
        harness.store().write(&order("x")).unwrap();
        let mut record: serde_json::Value = serde_json::from_slice(&harness.bytes("x").unwrap()).unwrap();
        record["id"] = id.into();
        harness.plant_bytes(id, &serde_json::to_vec(&record).unwrap());
        assert_eq!(harness.store().read(id).unwrap(), None, "id {id:?}");
    }

    let mut harness = H::new();
    harness.plant_unreadable("locked");
    let cut = ledger_cut(harness.ledger(), request(".hidden"), report());
    assert!(matches!(&cut, Answer::Refused(r) if r.rule == "bad-id"), "cut={cut:?}");
    let apply = ledger_apply(harness.ledger(), ".hidden", Step::Join { revision: "r1".into() }, report());
    assert!(matches!(&apply, Answer::Refused(r) if r.rule == "bad-id"), "apply={apply:?}");
    let need = ledger_need(harness.ledger(), ".hidden", &["src/x.rs".into()], report());
    assert!(matches!(&need, Answer::Refused(r) if r.rule == "bad-id"), "need={need:?}");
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

fn foreign_record_is_not_overwritten<H: StoreUnderTest>() {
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
        Step::Join { revision: "r1".into() },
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

macro_rules! contract {
    ($module:ident, $harness:ty) => {
        mod $module {
            use super::*;

            #[test]
            fn bad_id_refused() { super::bad_id_refused::<$harness>(); }
            #[test]
            fn id_case_clash_refused() { super::id_case_clash_refused::<$harness>(); }
            #[test]
            fn mismatched_id_file_reads_absent() { super::mismatched_id_file_reads_absent::<$harness>(); }
            #[test]
            fn foreign_record_is_not_overwritten() { super::foreign_record_is_not_overwritten::<$harness>(); }
            #[test]
            fn write_is_atomic() { super::write_is_atomic::<$harness>(); }
            #[test]
            fn torn_record_is_skipped() { super::torn_record_is_skipped::<$harness>(); }
            #[test]
            fn torn_named_record_raises() { super::torn_named_record_raises::<$harness>(); }
            #[test]
            fn access_error_is_raised() { super::access_error_is_raised::<$harness>(); }
            #[test]
            fn failed_transition_keeps_prior_bytes() { super::failed_transition_keeps_prior_bytes::<$harness>(); }
            #[test]
            fn stopped_batch_returns_completed() { super::stopped_batch_returns_completed::<$harness>(); }
        }
    };
}

contract!(memory, MemoryHarness);
contract!(file, FileHarness);
