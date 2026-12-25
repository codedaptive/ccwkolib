use super::ledger_read_tests::{fault, order, store_of, unreadable};
use super::{ledger_list, Answer, Ledger};
use crate::lifecycle::{LastOutcomes, OpenOrder, State};

#[test]
fn ledger_list_answers_every_open_order() {
    let open = order("wo-2", State::Joined);
    let listed = OpenOrder {
        order: open.clone(),
        last_outcomes: LastOutcomes { join: None, zone_test: None, push: None, failed_landing: None },
        gaps: vec![],
    };
    for (label, ledger, expected) in [
        ("off", Ledger::Disabled, Answer::Disabled),
        ("empty", Ledger::Enabled(store_of(&[])), Answer::Done(vec![])),
        ("closed left out", Ledger::Enabled(store_of(&[order("wo-1", State::Closed), open])), Answer::Done(vec![listed])),
        ("unreadable", Ledger::Enabled(unreadable("wo-1")), Answer::StoreFailed(fault())),
    ] {
        assert_eq!(ledger_list(&ledger), expected, "{label}");
    }
}
