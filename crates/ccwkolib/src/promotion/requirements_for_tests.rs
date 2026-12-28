use super::decode_policy_tests::{fixture_policy, owned};
use super::requirements_for;

#[test]
fn requirements_for_matches_keys_exactly() {
    let policy = fixture_policy();
    let default = ["zone-test", "combined-test", "agent-review"];
    for (label, transition, parent, expected) in [
        ("parent named", "integration", "hotfix", &["zone-test", "agent-review"][..]),
        ("parent not named", "integration", "develop-1.0", &default[..]),
        ("parent in another case", "integration", "Hotfix", &default[..]),
        ("no parents at all", "zone", "hotfix", &["zone-test"][..]),
    ] {
        assert_eq!(requirements_for(&policy, transition, parent), Ok(&owned(expected)[..]), "{label}");
    }
    for transition in ["release", "Integration"] {
        let refusal = requirements_for(&policy, transition, "hotfix").expect_err(transition);
        assert_eq!(refusal.rule, "transition-unknown", "{transition}");
        assert!(refusal.reason.contains(transition), "{}", refusal.reason);
    }
}
