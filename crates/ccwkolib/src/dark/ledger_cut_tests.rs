use super::ledger_read_tests::unreadable;
use super::{ledger_cut, Answer, Ledger, MemoryStore};
use crate::lifecycle::cut_tests::{report, request};
use crate::lifecycle::{CutRequest, Report};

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
