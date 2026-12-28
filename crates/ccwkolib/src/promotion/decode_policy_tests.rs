use std::collections::BTreeMap;

use super::{decode_policy, Policy, TransitionPolicy};

pub(super) fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

pub(super) fn fixture_policy() -> Policy {
    let zone = TransitionPolicy { default: owned(&["zone-test"]), parents: BTreeMap::new() };
    let integration = TransitionPolicy {
        default: owned(&["zone-test", "combined-test", "agent-review"]),
        parents: BTreeMap::from([("hotfix".into(), owned(&["zone-test", "agent-review"]))]),
    };
    Policy {
        transitions: BTreeMap::from([("zone".into(), zone), ("integration".into(), integration)]),
        reporters: BTreeMap::from([("agent-review".into(), owned(&["adams", "kong"]))]),
    }
}

fn zone_only(default: &[&str]) -> Policy {
    let zone = TransitionPolicy { default: owned(default), parents: BTreeMap::new() };
    Policy { transitions: BTreeMap::from([("zone".into(), zone)]), reporters: BTreeMap::new() }
}

const FIXTURE_POLICY: &str = r#"{"transitions": {"zone": {"default": ["zone-test"]},
    "integration": {"default": ["zone-test", "combined-test", "agent-review"],
    "parents": {"hotfix": ["zone-test", "agent-review"]}}},
    "reporters": {"agent-review": ["adams", "kong"]}}"#;

#[test]
fn policy_keys_exact_match() {
    for (label, text, expected) in [
        ("the fixture policy", FIXTURE_POLICY, fixture_policy()),
        ("an empty item list", r#"{"transitions": {"zone": {"default": []}}}"#, zone_only(&[])),
        ("alternatives kept as written", r#"{"transitions": {"zone": {"default": ["a|b"]}}}"#, zone_only(&["a|b"])),
    ] {
        assert_eq!(decode_policy(text), Ok(expected), "{label}");
    }
    for (label, text, named) in [
        ("unknown top-level key", r#"{"transitions": {}, "extra": {}}"#, "\"extra\""),
        ("no transitions", r#"{"reporters": {}}"#, "\"transitions\""),
        ("transitions an array", r#"{"transitions": []}"#, "transitions"),
        ("unknown key in a transition", r#"{"transitions": {"zone": {"default": [], "Parents": {}}}}"#, "\"Parents\""),
        ("no default", r#"{"transitions": {"zone": {"parents": {}}}}"#, "\"default\""),
        ("a policy that is not an object", "[]", "policy"),
        ("bad JSON", r#"{"transitions": "#, "line 1"),
        ("blank parent key", r#"{"transitions": {"zone": {"default": [], "parents": {" ": []}}}}"#, "transitions.zone.parents"),
        ("empty parent key", r#"{"transitions": {"zone": {"default": [], "parents": {"": []}}}}"#, "transitions.zone.parents"),
        ("bad item under a parent", r#"{"transitions": {"zone": {"default": [], "parents": {"p": [""]}}}}"#, "transitions.zone.parents.p[0]"),
        ("reporter key outside the id form", r#"{"transitions": {}, "reporters": {"agent review": ["adams"]}}"#, "agent review"),
        ("reporters value not an array", r#"{"transitions": {}, "reporters": {"docs": "adams"}}"#, "reporters.docs"),
        ("blank reporter", r#"{"transitions": {}, "reporters": {"docs": ["adams", " "]}}"#, "reporters.docs[1]"),
    ] {
        let refusal = decode_policy(text).expect_err(label);
        assert_eq!(refusal.rule, "bad-policy", "{label}");
        assert!(refusal.reason.contains(named), "{label}: {}", refusal.reason);
    }
}

#[test]
fn policy_items_refused() {
    for (label, list, named, item) in [
        ("not an array", r#""zone-test""#, "transitions.zone.default", None),
        ("a number", r#"["a", 7]"#, "transitions.zone.default[1]", None),
        ("empty", r#"["a", ""]"#, "transitions.zone.default[1]", None),
        ("blank", r#"[" "]"#, "transitions.zone.default[0]", None),
        ("empty alternative in the middle", r#"["a||b"]"#, "transitions.zone.default[0]", Some("a||b")),
        ("empty alternative first", r#"["|a"]"#, "transitions.zone.default[0]", Some("|a")),
        ("empty alternative last", r#"["a|"]"#, "transitions.zone.default[0]", Some("a|")),
        ("blank alternative", r#"["a| "]"#, "transitions.zone.default[0]", Some("a| ")),
        ("padded alternative", r#"["a| b"]"#, "transitions.zone.default[0]", Some("a| b")),
        ("inner space", r#"["zone test"]"#, "transitions.zone.default[0]", Some("zone test")),
        ("slash", r#"["a/b"]"#, "transitions.zone.default[0]", Some("a/b")),
    ] {
        let text = format!(r#"{{"transitions": {{"zone": {{"default": {list}}}}}}}"#);
        let refusal = decode_policy(&text).expect_err(label);
        assert_eq!(refusal.rule, "bad-policy", "{label}");
        assert!(refusal.reason.contains(named), "{label}: {}", refusal.reason);
        if let Some(item) = item {
            assert!(refusal.reason.contains(item), "{label}: {}", refusal.reason);
        }
    }
}
