use crate::answer_reply;
use ccwkolib::{Answer, Refusal, StoreError, StoreErrorKind};
use serde_json::json;

fn fault(kind: StoreErrorKind) -> Answer<u8> {
    Answer::StoreFailed(StoreError { kind, reason: "store /x failed".into() })
}

#[test]
fn each_answer_has_its_exit_code_and_body() {
    let refusal = Refusal { rule: "bad-time".into(), reason: "not a time".into() };
    let cases = [
        (Answer::Done(7), 0, json!({"ok": true, "seven": 7})),
        (Answer::Refused(refusal), 3, json!({"ok": false, "rule": "bad-time", "reason": "not a time"})),
        (fault(StoreErrorKind::Torn), 5, json!({"ok": false, "error": "torn", "reason": "store /x failed"})),
        (fault(StoreErrorKind::Access), 5, json!({"ok": false, "error": "access", "reason": "store /x failed"})),
        (fault(StoreErrorKind::Io), 5, json!({"ok": false, "error": "io", "reason": "store /x failed"})),
    ];
    for (answer, code, body) in cases {
        let label = format!("{answer:?}");
        let reply = answer_reply(answer, "work order wo-9", |done| json!({"ok": true, "seven": done}));
        assert_eq!((reply.code, reply.body), (code, body), "{label}");
    }
    for (answer, subject, code, key, name, mention) in [
        (Answer::<u8>::Disabled, "work order wo-9", 3, "rule", "store-not-named", "store"),
        (Answer::NotFound, "work order wo-9", 4, "error", "not-found", "no work order wo-9 in the store"),
        (Answer::NotFound, "set pair", 4, "error", "not-found", "no set pair in the store"),
    ] {
        let reply = answer_reply(answer, subject, |done| json!(done));
        assert_eq!(reply.code, code, "{name}");
        assert_eq!(reply.body["ok"], false, "{name}");
        assert_eq!(reply.body[key], name);
        assert!(reply.body["reason"].as_str().unwrap().contains(mention), "{name}");
    }
}
