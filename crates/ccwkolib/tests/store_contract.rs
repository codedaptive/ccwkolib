mod store_contract_support;

use std::io::Read;

use ccwkolib::{ledger_apply, Answer, Report, Step, Store, StoreErrorKind};
use store_contract_support::{order, FileHarness, MemoryHarness, StoreUnderTest};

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
