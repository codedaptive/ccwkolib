use super::cut_tests::{report, request};
use super::{cut, resolve_cleanup, HistoryEntry, HistoryEvent, Priority, Removal, Report, Step};

#[test]
fn resolve_cleanup_appends_once_and_retries_unchanged() {
    let untouched = cut(&[], request(), report()).unwrap();
    assert_eq!(resolve_cleanup(&untouched, report()), Ok(untouched.clone()));
    let mut failed = untouched;
    let mut entry = failed.history[0].clone();
    entry.event = HistoryEvent::Step(Step::Close {
        removal: Removal::Failed { error: "busy".into() },
    });
    failed.history.push(entry);
    let blank = Report { actor: " ".into(), ..report() };
    let refused = resolve_cleanup(&failed, blank).map_err(|refusal| refusal.rule);
    assert_eq!(refused, Err("evidence-missing".to_string()));
    let mut expected = failed.clone();
    expected.evidence.push("proof".into());
    expected.history.push(HistoryEntry {
        at: "2026-12-25T00:00:00Z".into(),
        actor: "actor".into(),
        event: HistoryEvent::CleanupResolved,
        priority: Priority::Routine,
        evidence: vec!["proof".into()],
    });
    let resolved = resolve_cleanup(&failed, report());
    assert_eq!(resolved, Ok(expected.clone()));
    assert_eq!(resolve_cleanup(&expected, report()), Ok(expected));
}
