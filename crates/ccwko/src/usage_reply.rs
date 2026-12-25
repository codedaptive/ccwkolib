use crate::Reply;
use serde_json::json;

pub fn usage_reply(reason: &str) -> Reply {
    Reply {
        code: 2,
        body: json!({"ok": false, "error": "usage", "reason": reason}),
    }
}
