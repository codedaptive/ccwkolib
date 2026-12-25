use crate::sets::{set_holding, LandingSet, SetMember};
use std::collections::BTreeMap;

fn set(name: &str, released: Option<&str>, ended: Option<&str>) -> LandingSet {
    LandingSet { name: name.into(), members: vec![SetMember { group: "app".into(), work_order: "a".into(), released_at: released.map(str::to_owned) }], named_at: "2026-12-25T00:00:00Z".into(), squashed: BTreeMap::new(), ended_at: ended.map(str::to_owned) }
}

#[test]
fn set_holding_finds_the_open_set_of_a_group() {
    let at = "2026-12-25T01:00:00Z";
    for (sets, group, expected) in [
        (vec![set("one", None, None)], "app", Some("one")),
        (vec![set("one", None, Some(at))], "app", None),
        (vec![set("one", Some(at), None)], "app", None),
        (vec![set("one", None, None)], "web", None),
        (vec![set("two", None, None), set("one", None, None)], "app", Some("two")),
    ] {
        assert_eq!(set_holding(&sets, group).map(|s| s.name.as_str()), expected, "{sets:?} {group}");
    }
}
