use super::decode_record::decode_record;
use super::encode_record::encode_record;
use super::StoreErrorKind;
use crate::lifecycle::{
    HistoryEntry, HistoryEvent, Partner, Priority, PromotionResult, Removal, ResultOutcome, State,
    Step, TestOutcome, WorkOrder,
};
use crate::scope::NeedEntry;

const VALID: &str = r#"{"id":"wo-1","group":"lib","parent":null,"attempt_of":null,"goal":"g",
    "done_when":"d","declared_paths":[],"needs":[],"partners":[],"folder":null,"state":"joined",
    "history":[{"at":"t1","actor":"lead","event":{"step":{"join":{"revision":"r1","set":null}}},
    "priority":"one","evidence":[]}],"evidence":[]}"#;

fn entry(event: HistoryEvent, priority: Priority) -> HistoryEntry {
    HistoryEntry {
        at: "t1".into(),
        actor: "lead".into(),
        event,
        priority,
        evidence: vec!["log".into()],
    }
}

fn result(id: &str, outcome: ResultOutcome, supersedes: Option<&str>) -> PromotionResult {
    PromotionResult {
        id: id.into(),
        name: "zone-test".into(),
        outcome,
        revision: "r1".into(),
        scope: "lib".into(),
        at: "t2".into(),
        actor: "coord".into(),
        evidence: vec!["log".into()],
        supersedes: supersedes.map(str::to_string),
    }
}

fn full_order() -> WorkOrder {
    WorkOrder {
        id: "wo-1".into(),
        group: "lib".into(),
        parent: Some("wo-0".into()),
        dependencies: vec!["producer-a".into(), "producer-b".into()],
        attempt_of: Some("wo-00".into()),
        goal: "say \"hi\"\nthen stop".into(),
        done_when: "done".into(),
        declared_paths: vec!["src".into()],
        needs: vec![NeedEntry {
            at: "t0".into(),
            path: "docs".into(),
            actor: "lead".into(),
        }],
        partners: vec![Partner {
            group: "wuji".into(),
            work_order: None,
            observed_revision: "abc".into(),
        }],
        folder: Some("wo/wo-1".into()),
        state: State::ZoneTested,
        history: vec![
            entry(HistoryEvent::Cut, Priority::Routine),
            entry(
                HistoryEvent::Step(Step::Close {
                    removal: Removal::Kept(vec!["a".into()]),
                }),
                Priority::One,
            ),
            entry(
                HistoryEvent::FailedLanding {
                    detail: "refused".into(),
                },
                Priority::One,
            ),
        ],
        evidence: vec!["receipt".into()],
        results: vec![
            result("zt-1", ResultOutcome::Fail, None),
            result("zt-2", ResultOutcome::Held, Some("zt-1")),
            result("zt-3", ResultOutcome::Pass, Some("zt-2")),
        ],
    }
}

fn literal_order() -> WorkOrder {
    WorkOrder {
        id: "wo-1".into(),
        group: "lib".into(),
        parent: None,
        dependencies: vec![],
        attempt_of: None,
        goal: "g".into(),
        done_when: "d".into(),
        declared_paths: vec![],
        needs: vec![],
        partners: vec![],
        folder: None,
        state: State::Joined,
        history: vec![HistoryEntry {
            at: "t1".into(),
            actor: "lead".into(),
            event: HistoryEvent::Step(Step::Join {
                revision: "r1".into(),
                set: None,
            }),
            priority: Priority::One,
            evidence: vec![],
        }],
        evidence: vec![],
        results: vec![],
    }
}

fn order_at(state: State, event: HistoryEvent, priority: Priority) -> WorkOrder {
    WorkOrder {
        state,
        history: vec![entry(event, priority)],
        ..literal_order()
    }
}

fn step_orders() -> Vec<(&'static str, WorkOrder)> {
    let test_pass = |outcome| Step::ZoneTestPass {
        revision: "r1".into(),
        outcome,
    };
    let close = |removal| Step::Close { removal };
    let join = Step::Join {
        revision: "r1".into(),
        set: None,
    };
    let push = Step::PushVerified {
        pushed: "r1".into(),
        remote: "r2".into(),
    };
    let failed = Removal::Failed {
        error: "busy".into(),
    };
    let withdraw = Step::Withdraw {
        reason: "moot".into(),
    };
    let steps = [
        ("join", State::Joined, join, Priority::Routine),
        ("test passed", State::ZoneTested, test_pass(TestOutcome::Passed), Priority::Routine),
        ("test failed", State::Joined, test_pass(TestOutcome::Failed), Priority::One),
        ("push", State::Pushed, push, Priority::Routine),
        ("close removed", State::Closed, close(Removal::Removed), Priority::Routine),
        ("close kept", State::Closed, close(Removal::Kept(vec!["a".into()])), Priority::One),
        ("close failed", State::Closed, close(failed), Priority::One),
        ("withdraw", State::Withdrawn, withdraw, Priority::Routine),
    ];
    let cut = order_at(State::Cut, HistoryEvent::Cut, Priority::Routine);
    let resolved = order_at(State::Closed, HistoryEvent::CleanupResolved, Priority::Routine);
    [("cut", cut), ("cleanup resolved", resolved)]
        .into_iter()
        .chain(steps.map(|(name, state, step, priority)| {
            (name, order_at(state, HistoryEvent::Step(step), priority))
        }))
        .collect()
}

#[test]
fn decode_record_reads_whole_records_only() {
    let torn = Err(StoreErrorKind::Torn);
    let extra_key = VALID.replacen(r#"{"id""#, r#"{"surprise":1,"id""#, 1);
    let extra_step_key = VALID.replace(r#""revision":"r1""#, r#""revision":"r1","surprise":1"#);
    let with_results = |results: &str| {
        VALID
            .replacen(r#"{"id""#, &format!(r#"{{"results":{results},"id""#), 1)
            .into_bytes()
    };
    let mut invalid: serde_json::Value = serde_json::from_str(VALID).unwrap();
    invalid["dependencies"] = serde_json::json!(["producer", null]);
    let mut rows = vec![
        ("round trip", encode_record(&full_order()), Ok(full_order())),
        ("malformed dependencies", invalid.to_string().into_bytes(), torn.clone()),
        ("no results key", VALID.into(), Ok(literal_order())),
        ("empty results", with_results("[]"), Ok(literal_order())),
        ("results not an array", with_results("{}"), torn.clone()),
        ("result with an unknown key", with_results(r#"[{"outcome":"pass","extra":"x"}]"#), torn.clone()),
        ("result with an unknown outcome", with_results(r#"[{"outcome":"maybe"}]"#), torn.clone()),
        ("cut short", b"{".to_vec(), torn.clone()),
        ("wrong shape", b"[]".to_vec(), torn.clone()),
        ("extra key", extra_key.into_bytes(), torn.clone()),
        ("extra step key", extra_step_key.into_bytes(), torn),
    ];
    for (name, order) in step_orders() {
        rows.push((name, encode_record(&order), Ok(order)));
    }
    for (name, bytes, expected) in rows {
        assert_eq!(
            decode_record(&bytes).map_err(|error| error.kind),
            expected,
            "{name}"
        );
    }
}
