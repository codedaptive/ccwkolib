use std::collections::BTreeMap;

use super::decode_policy_tests::owned;
use super::judge_name_tests::{result, T1};
use super::{evaluate, AlternativeStatus, AlternativeVerdict, Evaluation, ItemStatus, ItemVerdict, Revisions};
use crate::lifecycle::{PromotionResult, ResultOutcome};

fn at_r1(requirements: &[&str], results: &[PromotionResult]) -> Evaluation {
    let revisions = Revisions { default: "r1".into(), by_name: BTreeMap::new() };
    evaluate(&owned(requirements), &BTreeMap::new(), &revisions, "lib", results)
}

fn verdict(name: &str, revision: &str, status: AlternativeStatus, result: Option<&str>) -> AlternativeVerdict {
    AlternativeVerdict { name: name.into(), revision: revision.into(), status, result: result.map(String::from) }
}

#[test]
fn empty_list_is_eligible() {
    let expected = Evaluation { eligible: true, requirements: vec![], missing: vec![], failed: vec![], held: vec![], stale: vec![] };
    assert_eq!(at_r1(&[], &[result("z1", "zone-test", ResultOutcome::Fail, "r1", T1)]), expected);
}

#[test]
fn equal_time_fail_wins() {
    let results = [
        result("c1", "combined-test", ResultOutcome::Pass, "r1", T1),
        result("c2", "combined-test", ResultOutcome::Fail, "r1", T1),
    ];
    let expected = Evaluation {
        eligible: false,
        requirements: vec![ItemVerdict {
            requirement: "combined-test".into(),
            status: ItemStatus::Failed,
            alternatives: vec![verdict("combined-test", "r1", AlternativeStatus::Fail, Some("c2"))],
        }],
        missing: vec![], failed: owned(&["combined-test"]), held: vec![], stale: vec![],
    };
    assert_eq!(at_r1(&["combined-test"], &results), expected);
}

#[test]
fn item_takes_first_status_of_its_alternatives() {
    use AlternativeStatus::{Fail, Held, Missing, Pass, Stale};
    let results = [
        result("p", "pass", ResultOutcome::Pass, "r1", T1),
        result("f", "fail", ResultOutcome::Fail, "r1", T1),
        result("h", "held", ResultOutcome::Held, "r1", T1),
        result("s", "stale", ResultOutcome::Pass, "r0", T1),
    ];
    for (item, status, alternatives) in [
        ("fail|pass", ItemStatus::Satisfied, [("fail", Fail, Some("f")), ("pass", Pass, Some("p"))]),
        ("held|fail", ItemStatus::Failed, [("held", Held, Some("h")), ("fail", Fail, Some("f"))]),
        ("stale|held", ItemStatus::Held, [("stale", Stale, None), ("held", Held, Some("h"))]),
        ("none|stale", ItemStatus::Stale, [("none", Missing, None), ("stale", Stale, None)]),
        ("none|other", ItemStatus::Missing, [("none", Missing, None), ("other", Missing, None)]),
    ] {
        let answer = at_r1(&[item], &results);
        let expected = ItemVerdict {
            requirement: item.into(),
            status,
            alternatives: alternatives.map(|(name, status, id)| verdict(name, "r1", status, id)).into(),
        };
        assert_eq!(answer.requirements, [expected], "{item}");
        assert_eq!(answer.eligible, status == ItemStatus::Satisfied, "{item}");
    }
}

#[test]
fn unmet_items_listed_in_policy_order() {
    let results = [
        result("p", "pass", ResultOutcome::Pass, "r1", T1),
        result("f", "fail", ResultOutcome::Fail, "r1", T1),
        result("h", "held", ResultOutcome::Held, "r1", T1),
        result("s", "stale", ResultOutcome::Pass, "r0", T1),
    ];
    let answer = at_r1(&["z", "pass", "held", "none|fail", "stale", "a|b", "fail"], &results);
    assert!(!answer.eligible);
    assert_eq!(answer.missing, ["z", "a|b"]);
    assert_eq!(answer.failed, ["none|fail", "fail"]);
    assert_eq!(answer.held, ["held"]);
    assert_eq!(answer.stale, ["stale"]);
}

#[test]
fn unasked_revision_of_ignored() {
    let results = [result("z1", "zone-test", ResultOutcome::Pass, "r1", T1)];
    let revisions = Revisions {
        default: "r1".into(),
        by_name: BTreeMap::from([("combined-test".into(), "B1".into())]),
    };
    let answer = evaluate(&owned(&["zone-test"]), &BTreeMap::new(), &revisions, "lib", &results);
    assert_eq!(answer, at_r1(&["zone-test"], &results));
    assert!(answer.eligible);
    assert_eq!(answer.requirements[0].alternatives, [verdict("zone-test", "r1", AlternativeStatus::Pass, Some("z1"))]);
}

#[test]
fn each_name_judged_at_its_own_revision() {
    let results = [
        result("z1", "zone-test", ResultOutcome::Pass, "r1", T1),
        result("c1", "combined-test", ResultOutcome::Pass, "B1 p:T1", T1),
    ];
    let revisions = Revisions {
        default: "r1".into(),
        by_name: BTreeMap::from([("combined-test".into(), "B1 p:T1".into())]),
    };
    let answer = evaluate(&owned(&["zone-test", "combined-test"]), &BTreeMap::new(), &revisions, "lib", &results);
    assert!(answer.eligible);
    assert_eq!(answer.requirements[0].alternatives, [verdict("zone-test", "r1", AlternativeStatus::Pass, Some("z1"))]);
    assert_eq!(answer.requirements[1].alternatives, [verdict("combined-test", "B1 p:T1", AlternativeStatus::Pass, Some("c1"))]);
}
