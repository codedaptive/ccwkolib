use crate::lifecycle::{Partner, State, WorkOrder};
use crate::sets::{check_join_set, LandingSet, SetMember};
use std::collections::BTreeMap;

fn order() -> WorkOrder {
    WorkOrder { id: "wo1".into(), group: "web".into(), parent: None, dependencies: vec![], attempt_of: None, goal: "g".into(), done_when: "d".into(), declared_paths: vec![], needs: vec![], partners: vec![Partner { group: "app".into(), work_order: Some("wo2".into()), observed_revision: "rev".into() }], folder: None, state: State::Cut, history: vec![], evidence: vec![], results: vec![] }
}

fn record(id: &str, group: &str, attempt_of: Option<&str>) -> WorkOrder {
    let mut record = order();
    record.id = id.into();
    record.group = group.into();
    record.attempt_of = attempt_of.map(str::to_owned);
    record
}

fn set(name: &str, groups: &[(&str, &str)], ended: bool) -> LandingSet {
    LandingSet { name: name.into(), members: groups.iter().map(|(group, work_order)| SetMember { group: (*group).into(), work_order: (*work_order).into(), released_at: None }).collect(), named_at: "2026-12-25T00:00:00Z".into(), squashed: BTreeMap::new(), ended_at: ended.then(|| "2026-12-25T01:00:00Z".into()) }
}

#[test]
fn join_refuses_ended_set() {
    let sets = [set("set1", &[("web", "wo1"), ("app", "wo1")], true)];
    assert_eq!(check_join_set(&sets, &order(), Some("set1"), &[]).unwrap_err().rule, "set-ended");
}

#[test]
fn join_refuses_changed_members() {
    let sets = [set("set1", &[("web", "wo1"), ("app", "wo1"), ("db", "wo1")], false)];
    assert_eq!(check_join_set(&sets, &order(), Some("set1"), &[]).unwrap_err().rule, "set-mismatch");
}

#[test]
fn join_refuses_renamed_set() {
    let sets = [set("set2", &[("web", "wo1"), ("app", "wo1")], false)];
    assert_eq!(check_join_set(&sets, &order(), Some("set1"), &[]).unwrap_err().rule, "set-mismatch");
}

#[test]
fn join_partner_order_unrelated_to_member_refused() {
    let sets = [set("set1", &[("web", "wo1"), ("app", "wo3")], false)];
    for (case, records) in [
        ("predecessor", vec![record("wo3", "app", Some("wo2")), record("wo2", "app", None)]),
        ("unrelated", vec![record("wo2", "app", None)]),
        ("chain ends", vec![record("wo2", "app", Some("wo4")), record("wo4", "app", None)]),
        ("wrong group", vec![record("wo2", "db", Some("wo3"))]),
    ] {
        assert_eq!(check_join_set(&sets, &order(), Some("set1"), &records).unwrap_err().rule, "set-mismatch", "{case}");
    }
}

#[test]
fn join_partner_unknown_order_refused() {
    let sets = [set("set1", &[("web", "wo1"), ("app", "wo3")], false)];
    assert_eq!(check_join_set(&sets, &order(), Some("set1"), &[]).unwrap_err().rule, "set-mismatch");
}

#[test]
fn join_names_its_set() {
    for (sets, named, records, rule) in [
        (vec![set("set1", &[("web", "wo1"), ("app", "wo1")], false)], None, vec![], Some("set-mismatch")),
        (vec![], None, vec![], None),
        (vec![set("set1", &[("web", "other"), ("app", "wo1")], false)], Some("set1"), vec![], Some("set-mismatch")),
        (vec![set("set1", &[("web", "wo1"), ("app", "wo1")], false)], Some("set1"), vec![record("wo2", "app", Some("wo1"))], None),
    ] {
        let result = check_join_set(&sets, &order(), named, &records);
        match rule { Some(rule) => assert_eq!(result.unwrap_err().rule, rule), None => assert_eq!(result, Ok(())) }
    }
}
