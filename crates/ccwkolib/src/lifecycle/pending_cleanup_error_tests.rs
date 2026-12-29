use super::cut_tests::{report, request};
use super::pending_cleanup_error::pending_cleanup_error;
use super::{cut, HistoryEvent, Removal, Step};

#[test]
fn pending_cleanup_error_lasts_from_a_failed_close_until_resolved() {
    let close = |removal: Removal| HistoryEvent::Step(Step::Close { removal });
    let failed = || close(Removal::Failed { error: "busy".into() });
    let resolved = HistoryEvent::CleanupResolved;
    for (label, events, expected) in [
        ("never closed", vec![], None),
        ("removed", vec![close(Removal::Removed)], None),
        ("failed", vec![failed()], Some("busy")),
        ("repeat close", vec![failed(), close(Removal::Removed)], Some("busy")),
        ("resolved", vec![failed(), resolved.clone()], None),
        ("failed again", vec![failed(), resolved.clone(), failed()], Some("busy")),
    ] {
        let mut order = cut(&[], request(), report()).unwrap();
        for event in events {
            let mut entry = order.history[0].clone();
            entry.event = event;
            order.history.push(entry);
        }
        assert_eq!(pending_cleanup_error(&order), expected, "{label}");
    }
}
