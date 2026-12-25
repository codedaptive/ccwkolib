use super::{cut, CutRequest, HistoryEntry, HistoryEvent, Partner, Priority, Report, State, Step, WorkOrder};

fn report() -> Report {
    Report { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec!["proof".into()] }
}

fn request() -> CutRequest {
    CutRequest { id: "new".into(), group: "lib".into(), parent: None, attempt_of: None,
        goal: Some("goal".into()), done_when: Some("done".into()), declared_paths: vec![],
        partners: None, folder: None }
}

fn partner(group: &str) -> Partner {
    Partner { group: group.into(), work_order: None, observed_revision: format!("rev-{group}") }
}

fn predecessor(joined: bool) -> WorkOrder {
    WorkOrder { id: "prior".into(), group: "lib".into(), parent: None, attempt_of: None,
        goal: "prior goal".into(), done_when: "prior done".into(), declared_paths: vec![],
        needs: vec![], partners: vec![partner("A"), partner("B")], folder: None,
        state: if joined { State::Closed } else { State::Cut },
        history: if joined { vec![HistoryEntry { at: "earlier".into(), actor: "other".into(),
            event: HistoryEvent::Step(Step::Join { revision: "revision".into(), set: None }),
            priority: Priority::Routine, evidence: vec![] }] } else { vec![] }, evidence: vec![] }
}

#[test]
fn cut_refuses_missing_goal_or_done() {
    for (id, goal, done, rule) in [
        ("new", None, Some("done"), "missing-goal-or-done"),
        ("new", Some(""), Some("done"), "missing-goal-or-done"),
        ("new", Some("  "), Some("done"), "missing-goal-or-done"),
        ("new", Some("goal"), None, "missing-goal-or-done"),
        ("new", Some("goal"), Some(""), "missing-goal-or-done"),
        ("new", Some("goal"), Some("  "), "missing-goal-or-done"),
    ] {
        let mut input = request();
        input.id = id.into();
        input.goal = goal.map(str::to_string);
        input.done_when = done.map(str::to_string);
        assert_eq!(cut(&[], input, report()).unwrap_err().rule, rule, "{id} {goal:?} {done:?}");
    }
}

#[test]
fn bad_id_refused() {
    for (id, rule) in [
        ("a".repeat(129), Some("bad-id")),
        (".hidden".into(), Some("bad-id")),
        ("é".into(), Some("bad-id")),
        ("a/b".into(), Some("bad-id")),
        ("a".repeat(128), None),
        ("a..b".into(), None),
    ] {
        let mut input = request();
        input.id = id.clone();
        assert_eq!(cut(&[], input, report()).err().map(|refusal| refusal.rule), rule.map(str::to_string), "id {id:?}");
    }
}

#[test]
fn id_case_clash_refused() {
    let existing = vec![predecessor(true)];
    for (id, rule) in [("PRIOR", "id-clash"), ("Prior", "id-clash"), ("prior", "record-exists")] {
        let mut input = request();
        input.id = id.into();
        assert_eq!(cut(&existing, input, report()).unwrap_err().rule, rule, "id {id:?}");
    }
    let mut variant = predecessor(true);
    variant.id = "PRIOR".into();
    let both = vec![variant, predecessor(true)];
    let mut input = request();
    input.id = "prior".into();
    assert_eq!(cut(&both, input, report()).unwrap_err().rule, "record-exists");
}

#[test]
fn recut_cannot_replace_record() {
    let mut existing = vec![predecessor(true)];
    existing[0].id = "new".into();
    let saved = existing.clone();
    assert_eq!(cut(&existing, request(), report()).unwrap_err().rule, "record-exists");
    assert_eq!(existing, saved);
}

#[test]
fn recut_without_attempt_reads_nothing() {
    let result = cut(&[predecessor(true)], request(), report()).unwrap();
    assert!(result.partners.is_empty());
}

#[test]
fn recut_unknown_or_foreign_attempt_refused() {
    for (id, group, rule) in [("missing", "lib", "attempt-unknown"), ("prior", "other", "attempt-other-group")] {
        let mut prior = predecessor(true);
        prior.group = group.into();
        let mut input = request();
        input.attempt_of = Some(id.into());
        assert_eq!(cut(&[prior], input, report()).unwrap_err().rule, rule);
    }
}

#[test]
fn recut_unjoined_predecessor_reads_nothing() {
    let mut prior = predecessor(false);
    prior.state = State::Withdrawn;
    prior.history = vec![HistoryEntry { at: "earlier".into(), actor: "other".into(),
        event: HistoryEvent::Step(Step::Withdraw { reason: "withdrawn".into() }),
        priority: Priority::Routine, evidence: vec![] }];
    let mut input = request();
    input.attempt_of = Some("prior".into());
    assert!(cut(&[prior], input, report()).unwrap().partners.is_empty());
}

#[test]
fn recut_of_open_order_refused() {
    for state in [State::Cut, State::Joined, State::ZoneTested, State::Pushed] {
        let mut prior = predecessor(false);
        prior.state = state;
        let mut input = request();
        input.attempt_of = Some("prior".into());
        assert_eq!(cut(&[prior], input, report()).unwrap_err().rule, "attempt-still-open");
    }
}

#[test]
fn recut_given_partners_win() {
    let mut input = request();
    input.attempt_of = Some("prior".into());
    input.partners = Some(vec![partner("C")]);
    assert_eq!(cut(&[predecessor(true)], input, report()).unwrap().partners, vec![partner("C")]);
}

#[test]
fn recut_reads_predecessor_partners() {
    let mut input = request();
    input.attempt_of = Some("prior".into());
    let result = cut(&[predecessor(true)], input, report()).unwrap();
    assert_eq!(result.partners, vec![partner("A"), partner("B")]);
    assert_eq!(result.state, State::Cut);
    assert_eq!(result.goal, "goal");
    assert_eq!(result.done_when, "done");
    assert_eq!(result.attempt_of, Some("prior".into()));
    assert_eq!(result.history, vec![HistoryEntry { at: "2026-12-25T00:00:00Z".into(),
        actor: "actor".into(), event: HistoryEvent::Cut, priority: Priority::Routine,
        evidence: vec!["proof".into()] }]);
}
