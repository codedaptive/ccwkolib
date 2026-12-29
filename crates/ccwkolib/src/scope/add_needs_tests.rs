use super::{add_needs, NeedEntry};
use crate::lifecycle::{Report, State, WorkOrder};

#[test]
fn need_on_declared_path_is_kept() {
    let order = WorkOrder { id: "id".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec!["crates/gitio".into()],
        needs: vec![], partners: vec![], folder: None, state: State::Cut, history: vec![], evidence: vec![], results: vec![] };
    let report = Report { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec![] };
    let updated = add_needs(&order, &["crates/gitio".into(), "docs/".into()], &report).unwrap();
    assert_eq!(updated.needs, vec![
        NeedEntry { at: "2026-12-25T00:00:00Z".into(), path: "crates/gitio".into(), actor: "actor".into() },
        NeedEntry { at: "2026-12-25T00:00:00Z".into(), path: "docs".into(), actor: "actor".into() },
    ]);
}

#[test]
fn repeat_need_is_appended() {
    let order = WorkOrder { id: "id".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: "goal".into(), done_when: "done".into(), declared_paths: vec![],
        needs: vec![NeedEntry { at: "earlier".into(), path: "crates/gitio".into(), actor: "other".into() }],
        partners: vec![], folder: None, state: State::Cut, history: vec![], evidence: vec![], results: vec![] };
    let report = Report { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec![] };
    let updated = add_needs(&order, &["crates/gitio".into()], &report).unwrap();
    assert_eq!(updated.needs, vec![
        NeedEntry { at: "earlier".into(), path: "crates/gitio".into(), actor: "other".into() },
        NeedEntry { at: "2026-12-25T00:00:00Z".into(), path: "crates/gitio".into(), actor: "actor".into() },
    ]);
}
