use super::cut_tests::{report, request};
use super::{cleanup_pending, cut, CutRequest, HistoryEvent, PendingCleanup, Removal, Step};

#[test]
fn cleanup_pending_lists_only_unresolved_failures() {
    let order = |id: &str, removal: Removal| {
        let request = CutRequest { id: id.into(), ..request() };
        let mut order = cut(&[], request, report()).unwrap();
        let mut entry = order.history[0].clone();
        entry.event = HistoryEvent::Step(Step::Close { removal });
        order.history.push(entry);
        order
    };
    let failed = || Removal::Failed { error: "busy".into() };
    let orders = [order("C", failed()), order("A", Removal::Removed), order("B", failed())];
    let pending = |id: &str| PendingCleanup { id: id.into(), group: "lib".into(), error: "busy".into() };
    assert_eq!(cleanup_pending(&orders), vec![pending("B"), pending("C")]);
}
