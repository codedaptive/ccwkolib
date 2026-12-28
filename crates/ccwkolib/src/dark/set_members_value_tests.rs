use super::ledger_read_tests::order;
use super::set_members_value;
use crate::lifecycle::State;
use crate::sets::{LandingSet, SetMember};
use serde_json::json;

#[test]
fn set_members_value_has_the_published_shape() {
    let record = json!({
        "id": "app-1", "group": "lib", "parent": null, "attempt_of": null, "goal": "goal", "done_when": "done",
        "declared_paths": [], "needs": [], "partners": [], "folder": null, "state": "cut",
        "history": [], "evidence": [], "results": []
    });
    for (label, held, expected_record) in [
        ("with a record", Some(order("app-1", State::Cut)), record),
        ("without a record", None, json!(null)),
    ] {
        let member = SetMember { group: "app".into(), work_order: "app-1".into(), released_at: None };
        let set = LandingSet { name: "pair".into(), members: vec![member.clone()],
            named_at: "2026-12-25T10:00:00Z".into(), squashed: Default::default(), ended_at: None };
        let expected = json!({
            "set": {
                "name": "pair",
                "members": [{"group": "app", "work_order": "app-1", "released_at": null}],
                "named_at": "2026-12-25T10:00:00Z", "squashed": {}, "ended_at": null
            },
            "members": [{"group": "app", "work_order": "app-1", "record": expected_record}]
        });
        assert_eq!(set_members_value(&set, &[(member, held)]), expected, "{label}");
    }
}
