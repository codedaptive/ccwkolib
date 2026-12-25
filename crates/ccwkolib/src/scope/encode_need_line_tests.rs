use super::{encode_need_line, NeedEntry};

#[test]
fn encode_need_line_writes_keys_in_order() {
    let entry = NeedEntry {
        at: "2026-12-25T10:00:00Z".to_string(),
        path: "a\"b\nc".to_string(),
        actor: "bilby".to_string(),
    };
    assert_eq!(
        encode_need_line(&entry),
        r#"{"time":"2026-12-25T10:00:00Z","path":"a\"b\nc","actor":"bilby"}"#
    );
}
