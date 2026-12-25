use crate::dark::decode_set::decode_set;
use crate::dark::encode_set::encode_set;
use crate::dark::StoreErrorKind;
use crate::sets::{LandingSet, SetMember};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn set_record_round_trips() {
    let set = LandingSet { name: "pair".into(), members: vec![
        SetMember { group: "app".into(), work_order: "a".into(), released_at: Some("2026-12-25T01:00:00Z".into()) },
        SetMember { group: "web".into(), work_order: "b".into(), released_at: Some("2026-12-25T02:00:00Z".into()) },
    ], named_at: "2026-12-25T00:00:00Z".into(), squashed: BTreeMap::from([("app".into(), "change".into())]), ended_at: Some("2026-12-25T02:00:00Z".into()) };
    let bytes = encode_set(&set);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(), json!({"name":"pair", "members":[{"group":"app", "work_order":"a", "released_at":"2026-12-25T01:00:00Z"}, {"group":"web", "work_order":"b", "released_at":"2026-12-25T02:00:00Z"}], "named_at":"2026-12-25T00:00:00Z", "squashed":{"app":"change"}, "ended_at":"2026-12-25T02:00:00Z"}));
    assert_eq!(decode_set(&bytes), Ok(set));
}

#[test]
fn torn_set_record_refused() {
    for (label, bytes) in [
        ("not json", r#"{"#),
        ("missing key", r#"{"name":"pair","members":[],"named_at":"2026-12-25T00:00:00Z","squashed":{}}"#),
        ("extra key", r#"{"name":"pair","members":[],"named_at":"2026-12-25T00:00:00Z","squashed":{},"ended_at":null,"extra":1}"#),
        ("number release", r#"{"name":"pair","members":[{"group":"app","work_order":"a","released_at":1}],"named_at":"2026-12-25T00:00:00Z","squashed":{},"ended_at":null}"#),
    ] {
        assert_eq!(decode_set(bytes.as_bytes()).unwrap_err().kind, StoreErrorKind::Torn, "{label}");
    }
}
