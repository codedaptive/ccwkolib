use super::ledger_read_tests::{order, store_of, unreadable};
use super::{ledger_cut, Answer, Ledger, MemoryRecord, MemoryStore, Store, StoreErrorKind};
use crate::lifecycle::cut_tests::{report, request};
use crate::lifecycle::{
    CutRequest, HistoryEntry, HistoryEvent, Partner, Priority, Report, State, Step, WorkOrder,
};

#[test]
fn ledger_cut_inherits_from_a_predecessor_beside_or_as_the_producer() {
    let partners = vec![Partner {
        group: "cli".into(),
        work_order: Some("cli-1".into()),
        observed_revision: "rev-cli".into(),
    }];
    let joined = HistoryEntry {
        at: "2026-12-24T00:00:00Z".into(),
        actor: "actor".into(),
        event: HistoryEvent::Step(Step::Join { revision: "rev-lib".into(), set: None }),
        priority: Priority::Routine,
        evidence: vec![],
    };
    let child = |id: &str, state: State| WorkOrder { parent: Some("P".into()), ..order(id, state) };
    let ended = |id: &str| WorkOrder {
        partners: partners.clone(),
        history: vec![joined.clone()],
        ..child(id, State::Closed)
    };
    for (label, prior, stored) in [
        ("distinct", "B", vec![order("P", State::Cut), child("A", State::Cut), ended("B")]),
        ("overlapping", "A", vec![order("P", State::Cut), ended("A")]),
    ] {
        let store = store_of(&stored);
        let (writes, records) = (store.writes, store.records.clone());
        let input = CutRequest {
            parent: Some("P".into()),
            dependencies: vec!["A".into()],
            attempt_of: Some(prior.into()),
            ..request()
        };
        let mut ledger = Ledger::Enabled(store);
        let answer = ledger_cut(&mut ledger, input, report());
        let Answer::Done(cut) = answer else { panic!("{label}: {answer:?}") };
        let Ledger::Enabled(store) = ledger else { panic!("{label}: disabled") };
        assert_eq!(cut.partners, partners, "{label}");
        assert_eq!(cut.attempt_of.as_deref(), Some(prior), "{label}");
        assert_eq!(cut.dependencies, ["A"], "{label}");
        assert_eq!(store.read("new"), Ok(Some(cut)), "{label}");
        assert_eq!(store.writes, writes + 1, "{label}");
        let mut others = store.records;
        others.remove("new");
        assert_eq!(others, records, "{label}");
    }
}

#[test]
fn ledger_cut_requires_whole_named_records_only_for_dependencies() {
    let mut producer = order("A", State::Cut);
    producer.parent = Some("P".into());
    for (torn, depends) in [("A", true), ("P", true), ("P", false)] {
        let mut store = store_of(&[order("P", State::Cut), producer.clone()]);
        store.records.insert(torn.into(), MemoryRecord::Bytes(vec![b'{']));
        let input = CutRequest {
            parent: Some("P".into()),
            dependencies: if depends { vec!["A".into()] } else { vec![] },
            ..request()
        };
        let mut ledger = Ledger::Enabled(store);
        let answer = ledger_cut(&mut ledger, input, report());
        let Ledger::Enabled(store) = ledger else { panic!("disabled") };
        if depends {
            assert!(matches!(answer, Answer::StoreFailed(error) if error.kind == StoreErrorKind::Torn), "{torn}");
            assert!(!store.records.contains_key("new"), "{torn}");
        } else {
            assert!(matches!(answer, Answer::Done(order) if order.parent.as_deref() == Some("P")));
        }
    }
}

#[test]
fn ledger_cut_refuses_a_bad_request_before_the_store_is_touched() {
    let no_goal = || CutRequest { goal: None, ..request() };
    let bad_path = CutRequest { declared_paths: vec!["../b".into()], ..request() };
    let bad_time = Report { at: "yesterday".into(), ..report() };
    for (label, store, request, report, rule) in [
        ("empty store", MemoryStore::default(), no_goal(), report(), "missing-goal-or-done"),
        ("no goal", unreadable("wo-1"), no_goal(), report(), "missing-goal-or-done"),
        ("bad path", unreadable("wo-1"), bad_path, report(), "bad-path"),
        ("bad time", unreadable("wo-1"), request(), bad_time, "bad-time"),
    ] {
        let records = store.records.clone();
        let mut ledger = Ledger::Enabled(store);
        let answer = ledger_cut(&mut ledger, request, report);
        assert!(matches!(&answer, Answer::Refused(refusal) if refusal.rule == rule), "{label}: {answer:?}");
        let Ledger::Enabled(store) = ledger else { panic!("{label}: disabled") };
        assert_eq!((store.writes, store.records), (0, records), "{label}");
    }
}
