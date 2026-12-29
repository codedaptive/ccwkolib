use ccwkolib::{
    ledger_apply, ledger_cut, ledger_fail_landing, ledger_failures, ledger_list, ledger_need, ledger_open, ledger_read,
    ledger_evaluate, ledger_result, ledger_set, ledger_set_end, ledger_set_holding, ledger_set_name,
    ledger_feature, ledger_cleanup_pending, ledger_cleanup_resolved, ledger_add_dependency,
    Answer, CutRequest, EvaluationRequest, Ledger, MemoryStore, Mode, PromotionResult, Removal,
    Report, ResultOutcome, Revisions, Settings, Step, Store,
};

fn request() -> CutRequest {
    CutRequest { id: "example-1".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: None,
        goal: Some("goal".into()), done_when: Some("done".into()), declared_paths: vec![],
        partners: None, folder: None }
}

fn report() -> Report {
    Report { at: "2026-12-25T00:00:00Z".into(), actor: "actor".into(), evidence: vec![] }
}

#[test]
fn disabled_entry_points_touch_no_store() {
    let Answer::Done(mut ledger) = ledger_open::<MemoryStore>(&Settings::default(), |_| panic!("connect called")) else {
        panic!("the off ledger did not open")
    };
    assert_eq!(ledger_cut(&mut ledger, request(), report()), Answer::Disabled);
    assert_eq!(ledger_apply(&mut ledger, "example-1", Step::Close { removal: Removal::Removed }, report()), Answer::Disabled);
    assert_eq!(ledger_need(&mut ledger, "example-1", &["src".into()], report()), Answer::Disabled);
    assert_eq!(ledger_set_name(&mut ledger, "pair", &[], "2026-01-01T00:00:00Z"), Answer::Disabled);
    assert_eq!(ledger_set_end(&mut ledger, "pair", "2026-01-01T00:00:00Z"), Answer::Disabled);
    assert_eq!(ledger_set(&mut ledger, "pair"), Answer::Disabled);
    assert_eq!(ledger_set_holding(&mut ledger, "lib"), Answer::Disabled);
    assert_eq!(ledger_fail_landing(&mut ledger, "example-1", "conflict".into(), report()), Answer::Disabled);
    let result = PromotionResult {
        id: "z1".into(), name: "zone-test".into(), outcome: ResultOutcome::Pass,
        revision: "r1".into(), scope: "lib".into(), at: "2026-12-25T00:00:00Z".into(),
        actor: "dan".into(), evidence: vec![], supersedes: None,
    };
    let evaluation = EvaluationRequest {
        transition: "zone".into(), parent: "develop-1.0".into(), scope: "lib".into(),
        revisions: Revisions { default: "r1".into(), by_name: Default::default() },
        policy: r#"{"transitions":{"zone":{"default":["zone-test"]}}}"#.into(), results: None,
    };
    assert_eq!(ledger_result(&mut ledger, "example-1", result), Answer::Disabled);
    assert_eq!(ledger_evaluate(&ledger, "example-1", &evaluation), Answer::Disabled);
    assert_eq!(ledger_read(&ledger, "example-1"), Answer::Disabled);
    assert_eq!(ledger_list(&ledger), Answer::Disabled);
    assert_eq!(ledger_feature(&ledger, "example-1"), Answer::Disabled);
    assert_eq!(ledger_add_dependency(&mut ledger, "example-1", "producer", report()), Answer::Disabled);
    assert_eq!(ledger_cleanup_pending(&ledger), Answer::Disabled);
    assert_eq!(ledger_cleanup_resolved(&mut ledger, "example-1", report()), Answer::Disabled);
    assert_eq!(ledger_failures(&ledger), Answer::Disabled);
    assert!(matches!(ledger, Ledger::Disabled));

    let settings = Settings { mode: Mode::On, store: Some("memory".into()) };
    let Answer::Done(mut enabled) = ledger_open(&settings, |_| Ok(MemoryStore::default())) else {
        panic!("the enabled ledger did not open")
    };
    assert!(matches!(ledger_cut(&mut enabled, request(), report()), Answer::Done(_)));
    match enabled {
        Ledger::Enabled(store) => {
            assert_eq!(store.writes, 1);
            let ids: Vec<String> = store.read_all().unwrap().into_iter().map(|order| order.id).collect();
            assert_eq!(ids, vec!["example-1"]);
        },
        Ledger::Disabled => panic!("enabled ledger became disabled"),
    }
}
