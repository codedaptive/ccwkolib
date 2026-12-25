use crate::sets::{end_set, LandingSet, SetMember};
use std::collections::BTreeMap;

fn set() -> LandingSet {
    LandingSet { name: "pair".into(), members: vec![
        SetMember { group: "app".into(), work_order: "a".into(), released_at: Some("2026-12-25T01:00:00Z".into()) },
        SetMember { group: "web".into(), work_order: "b".into(), released_at: None },
    ], named_at: "2026-12-25T00:00:00Z".into(), squashed: BTreeMap::new(), ended_at: None }
}

#[test]
fn manual_end_releases_only_open_members() {
    let result = end_set(&set(), "2026-12-25T02:00:00Z").unwrap();
    assert_eq!(result.members[0].released_at.as_deref(), Some("2026-12-25T01:00:00Z"));
    assert_eq!(result.members[1].released_at.as_deref(), Some("2026-12-25T02:00:00Z"));
    assert_eq!(result.ended_at.as_deref(), Some("2026-12-25T02:00:00Z"));
}

#[test]
fn set_end_on_ended_set_changes_nothing() {
    let mut input = set();
    input.ended_at = Some("2026-12-25T01:00:00Z".into());
    assert_eq!(end_set(&input, "2026-12-25T02:00:00Z"), Ok(input));
}
