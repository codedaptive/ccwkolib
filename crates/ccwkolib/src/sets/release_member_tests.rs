use crate::sets::{release_member, LandingSet, SetMember};
use std::collections::BTreeMap;

#[test]
fn released_member_stays_released() {
    let input = LandingSet { name: "pair".into(), members: vec![
        SetMember { group: "app".into(), work_order: "a".into(), released_at: Some("2026-12-25T01:00:00Z".into()) },
        SetMember { group: "web".into(), work_order: "b".into(), released_at: None },
    ], named_at: "2026-12-25T00:00:00Z".into(), squashed: BTreeMap::new(), ended_at: None };
    let first = release_member(&input, "app", "a", "2026-12-25T02:00:00Z");
    assert_eq!(first, input);
    let result = release_member(&first, "web", "b", "2026-12-25T02:00:00Z");
    assert_eq!(result.members[0].released_at.as_deref(), Some("2026-12-25T01:00:00Z"));
    assert_eq!(result.members[1].released_at.as_deref(), Some("2026-12-25T02:00:00Z"));
    assert_eq!(result.ended_at.as_deref(), Some("2026-12-25T02:00:00Z"));
}
