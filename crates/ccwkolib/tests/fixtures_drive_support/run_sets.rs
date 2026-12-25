use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use ccwkolib::{ledger_apply, ledger_set_end, ledger_set_holding, Answer, FileStore, LandingSet, Ledger, MemoryRecord, MemoryStore, Partner, Report, SetMember, Step, Store};
use serde_json::{json, Value};
use super::scope_record;

const TIME: &str = "2026-01-01T00:00:00Z";

struct FixtureFolder(std::path::PathBuf);

impl Drop for FixtureFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

pub fn fixture_set(value: &Value) -> LandingSet {
    LandingSet {
        name: value["name"].as_str().unwrap().into(),
        members: value["members"].as_array().unwrap().iter().map(|member| SetMember {
            group: member["group"].as_str().unwrap().into(),
            work_order: member["work_order"].as_str().unwrap().into(),
            released_at: None,
        }).collect(),
        named_at: value["named_at"].as_str().unwrap_or(TIME).into(),
        squashed: Default::default(),
        ended_at: None,
    }
}

pub fn members_json(set: &LandingSet) -> Value {
    Value::Array(set.members.iter().map(|member| json!({"group": member.group, "work_order": member.work_order})).collect())
}

pub fn run_sets(case: &Value) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    run(case, MemoryStore::default(), |store, id| match &store.records[id] {
        MemoryRecord::Bytes(bytes) => bytes.clone(),
        _ => panic!("record is unreadable"),
    });
    let folder = FixtureFolder(std::env::temp_dir().join(format!("ccwkolib-sets-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
    let mut store = FileStore::create(&folder.0).unwrap();
    store.hold(|_| ()).unwrap();
    run(case, store, |_, id| fs::read(folder.0.join(format!("{id}.json"))).unwrap());
}

fn run<S: Store>(case: &Value, mut store: S, bytes: impl Fn(&S, &str) -> Vec<u8>) {
    let input = &case["input"];
    let expected = &case["expected"];
    match input["operation"].as_str().unwrap() {
        "zone_set" => {
            for value in input["sets"].as_array().unwrap() { store.write_set(&fixture_set(value)).unwrap(); }
            let mut ledger = Ledger::Enabled(store);
            let group = input["group"].as_str().unwrap();
            let Answer::Done(Some(set)) = ledger_set_holding(&mut ledger, group) else { panic!("expected holding set") };
            assert_eq!(set.name, expected["result"]["name"].as_str().unwrap());
            assert_eq!(members_json(&set), expected["result"]["members"]);
            let partners: Vec<_> = set.members.iter().filter(|member| member.group != group).map(|member| member.group.clone()).collect();
            assert_eq!(json!(partners), expected["result"]["partners"]);
        }
        "set-end" => {
            store.write_set(&fixture_set(&input["original"])).unwrap();
            let mut ledger = Ledger::Enabled(store);
            let Answer::Done(ended) = ledger_set_end(&mut ledger, input["name"].as_str().unwrap(), TIME) else { panic!("expected ended set") };
            assert_eq!(ended.ended_at.as_deref(), Some(TIME));
            let Ledger::Enabled(mut store) = ledger else { panic!("disabled") };
            store.write_set(&fixture_set(&input["sets"][0])).unwrap();
            let sets = store.read_sets().unwrap();
            assert_eq!(sets.len(), 1);
            let remaining = &expected["result"]["remaining_sets"][0];
            assert_eq!(sets[0].name, remaining["name"].as_str().unwrap());
            assert_eq!(members_json(&sets[0]), remaining["members"]);
            assert_eq!(sets[0].named_at, remaining["named_at"].as_str().unwrap());
            assert_eq!(sets[0].ended_at, None);
        }
        "join" => join(case, store, bytes),
        other => panic!("unknown set operation {other}"),
    }
}

fn join<S: Store>(case: &Value, mut store: S, bytes: impl Fn(&S, &str) -> Vec<u8>) {
    let input = &case["input"];
    let mut order = scope_record(&input["record"]);
    order.partners = input["record"]["partners"].as_array().unwrap().iter().map(|partner| Partner {
        group: partner["group"].as_str().unwrap().into(),
        work_order: partner["work_order"].as_str().map(String::from),
        observed_revision: "fixture".into(),
    }).collect();
    store.write(&order).unwrap();
    let name = input.get("initial_set").unwrap_or(&input["set"])["name"].as_str().unwrap();
    let ended = case["name"] == "join_refuses_ended_set_dan2x";
    let mut set = fixture_set(if ended { &input["initial_set"] } else { input.get("current_set").unwrap_or(&input["set"]) });
    if ended { set.ended_at = Some(TIME.into()); }
    store.write_set(&set).unwrap();
    let before = bytes(&store, &order.id);
    let mut ledger = Ledger::Enabled(store);
    let answer = ledger_apply(&mut ledger, &order.id, Step::Join { revision: "fixture".into(), set: Some(name.into()) }, Report { at: TIME.into(), actor: "fixture".into(), evidence: vec![] });
    let Ledger::Enabled(store) = ledger else { panic!("disabled") };
    if case["expected"].get("refused").is_some() {
        let Answer::Refused(refusal) = answer else { panic!("expected refusal, got {answer:?}") };
        assert_eq!(refusal.rule, if ended { "set-ended" } else { "set-mismatch" });
        assert_eq!(bytes(&store, &order.id), before);
        return;
    }
    let Answer::Done(saved) = answer else { panic!("expected join, got {answer:?}") };
    assert_eq!(store.read(&order.id).unwrap(), Some(saved.clone()));
    let actual: Vec<_> = saved.partners.iter().map(|partner| (partner.group.as_str(), partner.work_order.as_deref())).collect();
    let expected: Vec<_> = case["expected"]["result"]["partners"].as_array().unwrap().iter().map(|partner| (partner["group"].as_str().unwrap(), partner["work_order"].as_str())).collect();
    assert_eq!(actual, expected);
}
