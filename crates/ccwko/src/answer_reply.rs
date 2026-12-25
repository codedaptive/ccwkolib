use crate::Reply;
use ccwkolib::{Answer, StoreErrorKind};
use serde_json::{json, Value};

pub fn answer_reply<T>(answer: Answer<T>, id: &str, value: impl FnOnce(T) -> Value) -> Reply {
    let (code, body) = match answer {
        Answer::Done(done) => (0, value(done)),
        Answer::Refused(refusal) => (
            3,
            json!({"ok": false, "rule": refusal.rule, "reason": refusal.reason}),
        ),
        Answer::Disabled => (
            3,
            json!({"ok": false, "rule": "store-not-named", "reason": "the ledger is off: no store is named"}),
        ),
        Answer::NotFound => (
            4,
            json!({"ok": false, "error": "not-found", "reason": format!("no work order {id} in the store")}),
        ),
        Answer::StoreFailed(fault) => (
            5,
            json!({"ok": false, "error": kind_name(fault.kind), "reason": fault.reason}),
        ),
    };
    Reply { code, body }
}

fn kind_name(kind: StoreErrorKind) -> &'static str {
    match kind {
        StoreErrorKind::Torn => "torn",
        StoreErrorKind::Access => "access",
        StoreErrorKind::Io => "io",
    }
}
