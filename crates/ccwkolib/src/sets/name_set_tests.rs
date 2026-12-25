use crate::sets::{name_set, LandingSet, SetMember};
use std::collections::BTreeMap;

const AT: &str = "2026-12-25T00:00:00Z";

fn member(group: &str, released: Option<&str>) -> SetMember {
    SetMember { group: group.into(), work_order: "wo1".into(), released_at: released.map(str::to_owned) }
}

#[test]
fn set_needs_two_members() {
    for (members, rule) in [
        (vec![], Some("set-too-small")),
        (vec![member("app", None)], Some("set-too-small")),
        (vec![member("app", Some(AT)), member("web", None)], None),
    ] {
        let result = name_set(&[], "pair", &members, AT);
        if let Some(rule) = rule {
            assert_eq!(result.unwrap_err().rule, rule, "{members:?}");
        } else {
            assert_eq!(result.unwrap(), LandingSet { name: "pair".into(), members: vec![member("app", None), member("web", None)], named_at: AT.into(), squashed: BTreeMap::new(), ended_at: None });
        }
    }
}

#[test]
fn group_in_one_set_only() {
    for (name, released, ended, rule) in [
        ("pair", None, None, Some("group-in-other-set")),
        ("pair", Some(AT), None, None),
        ("pair", None, Some(AT), None),
        ("other", None, None, None),
    ] {
        let existing = LandingSet { name: "other".into(), members: vec![member("app", released)], named_at: AT.into(), squashed: BTreeMap::new(), ended_at: ended.map(str::to_owned) };
        let result = name_set(&[existing], name, &[member("app", None), member("web", None)], AT);
        match rule { Some(rule) => assert_eq!(result.unwrap_err().rule, rule), None => assert!(result.is_ok()) }
    }
}

#[test]
fn set_name_case_clash_refused() {
    for (name, reason) in [
        ("PAIR", Some("name \"PAIR\" differs only in case from set \"pair\"")),
        ("Pair", Some("name \"Pair\" differs only in case from set \"pair\"")),
        ("pair", None),
    ] {
        let existing = LandingSet { name: "pair".into(), members: vec![member("app", None), member("web", None)], named_at: AT.into(), squashed: BTreeMap::new(), ended_at: None };
        let result = name_set(&[existing], name, &[member("app", None), member("web", None)], AT);
        match reason {
            Some(reason) => { let refusal = result.unwrap_err(); assert_eq!(refusal.rule, "id-clash", "{name:?}"); assert_eq!(refusal.reason, reason, "{name:?}"); }
            None => assert_eq!(result.unwrap().name, "pair"),
        }
    }
}

#[test]
fn bad_set_name_refused() {
    for (name, at, rule) in [
        ("", AT, Some("bad-id")), ("a/b", AT, Some("bad-id")), ("..", AT, Some("bad-id")),
        ("a\nb", AT, Some("bad-id")), ("pair", AT, None),
        ("pair", "2026-02-30T00:00:00Z", Some("bad-time")), ("pair", "", Some("evidence-missing")),
    ] {
        let result = name_set(&[], name, &[member("app", None), member("web", None)], at);
        match rule { Some(rule) => assert_eq!(result.unwrap_err().rule, rule, "{name:?} {at:?}"), None => assert!(result.is_ok()) }
    }
}
