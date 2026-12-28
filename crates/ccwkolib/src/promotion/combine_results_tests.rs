use super::combine_results;
use super::judge_name_tests::{result, superseding, T1};
use crate::lifecycle::{PromotionResult, ResultOutcome};

fn zone_test(id: &str) -> PromotionResult {
    result(id, "zone-test", ResultOutcome::Pass, "r1", T1)
}

#[test]
fn combine_results_checks_each_given_result_against_those_before_it() {
    let stored = [zone_test("s2"), zone_test("s1")];
    for (label, given, expected) in [
        ("none given", vec![], Ok(vec!["s2", "s1"])),
        ("given after stored, in order", vec![zone_test("g2"), zone_test("g1")], Ok(vec!["s2", "s1", "g2", "g1"])),
        ("supersedes a stored one", vec![superseding("s1", zone_test("g1"))], Ok(vec!["s2", "s1", "g1"])),
        ("supersedes one given before it", vec![zone_test("g1"), superseding("g1", zone_test("g2"))], Ok(vec!["s2", "s1", "g1", "g2"])),
        ("supersedes one given after it", vec![superseding("g2", zone_test("g1")), zone_test("g2")], Err("supersedes-unknown")),
        ("id already stored", vec![zone_test("s1")], Err("result-exists")),
        ("id given twice", vec![zone_test("g1"), zone_test("g1")], Err("result-exists")),
        ("blank scope", vec![PromotionResult { scope: " ".into(), ..zone_test("g1") }], Err("evidence-missing")),
    ] {
        let combined = combine_results(&stored, given);
        let ids = combined.as_ref().map(|results| results.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>());
        assert_eq!(ids.map_err(|refusal| refusal.rule.as_str()), expected, "{label}");
    }
}
