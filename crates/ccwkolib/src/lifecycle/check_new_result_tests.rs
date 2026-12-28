use super::{check_new_result, PromotionResult, ResultOutcome};

pub(super) fn result(id: &str) -> PromotionResult {
    PromotionResult { id: id.into(), name: "zone-test".into(), outcome: ResultOutcome::Pass,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T00:00:00Z".into(),
        actor: "coord".into(), evidence: vec!["log".into()], supersedes: None }
}

fn superseding(id: &str) -> PromotionResult {
    PromotionResult { supersedes: Some(id.into()), ..result("zt-2") }
}

fn rule_of(earlier: &[PromotionResult], new: &PromotionResult) -> Option<String> {
    check_new_result(earlier, new).err().map(|refusal| refusal.rule)
}

#[test]
fn result_fields_refused_in_order() {
    let earlier = [result("zt-1")];
    let valid = || result("zt-2");
    for (label, new, expected) in [
        ("valid", valid(), None),
        ("no evidence", PromotionResult { evidence: vec![], ..valid() }, None),
        ("empty id", PromotionResult { id: "".into(), ..valid() }, Some("evidence-missing")),
        ("blank name", PromotionResult { name: " \t".into(), ..valid() }, Some("evidence-missing")),
        ("blank revision", PromotionResult { revision: " ".into(), ..valid() }, Some("evidence-missing")),
        ("empty scope", PromotionResult { scope: "".into(), ..valid() }, Some("evidence-missing")),
        ("blank time", PromotionResult { at: " ".into(), ..valid() }, Some("evidence-missing")),
        ("empty actor", PromotionResult { actor: "".into(), ..valid() }, Some("evidence-missing")),
        ("impossible date", PromotionResult { at: "2026-02-30T00:00:00Z".into(), ..valid() }, Some("bad-time")),
        ("slash in id", PromotionResult { id: "a/b".into(), ..valid() }, Some("bad-id")),
        ("leading dot in name", PromotionResult { name: ".x".into(), ..valid() }, Some("bad-id")),
        ("blank scope before bad time", PromotionResult { scope: "".into(), at: "noon".into(), ..valid() }, Some("evidence-missing")),
        ("bad time before bad id", PromotionResult { at: "noon".into(), id: "a/b".into(), ..valid() }, Some("bad-time")),
        ("bad name before clash", PromotionResult { name: ".x".into(), ..result("zt-1") }, Some("bad-id")),
        ("clash before supersedes", PromotionResult { supersedes: Some("none".into()), ..result("zt-1") }, Some("result-exists")),
    ] {
        assert_eq!(rule_of(&earlier, &new).as_deref(), expected, "{label}");
    }
}

#[test]
fn result_id_clash_refused() {
    let earlier = [result("zt-1")];
    let other = PromotionResult { name: "agent-review".into(), revision: "r2".into(), ..result("zt-1") };
    for (label, new, expected) in [
        ("same id", result("zt-1"), Some("result-exists")),
        ("same id, other name", other, Some("result-exists")),
        ("other case", result("ZT-1"), None),
    ] {
        assert_eq!(rule_of(&earlier, &new).as_deref(), expected, "{label}");
    }
}

#[test]
fn supersedes_unknown_refused() {
    let earlier = [result("zt-1"), PromotionResult { revision: "r0".into(), ..result("zt-0") }];
    for (label, new, expected) in [
        ("absent id", superseding("zt-9"), Some("supersedes-unknown")),
        ("its own id", superseding("zt-2"), Some("supersedes-unknown")),
        ("same revision", superseding("zt-1"), None),
        ("another revision", superseding("zt-0"), None),
    ] {
        assert_eq!(rule_of(&earlier, &new).as_deref(), expected, "{label}");
    }
}

#[test]
fn supersedes_other_name_refused() {
    for (label, earlier) in [
        ("other name", PromotionResult { name: "agent-review".into(), ..result("zt-1") }),
        ("other scope", PromotionResult { scope: "web".into(), ..result("zt-1") }),
    ] {
        assert_eq!(rule_of(&[earlier], &superseding("zt-1")).as_deref(), Some("supersedes-unknown"), "{label}");
    }
}
