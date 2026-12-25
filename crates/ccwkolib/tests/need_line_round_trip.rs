use ccwkolib::{encode_need_line, parse_need_log, NeedEntry};

#[test]
fn need_line_round_trip() {
    let entries = [
        ("2026-12-25T10:00:00Z", "crates/gitio", "bilby"),
        ("2026-12-25T11:00:00Z", "a\"b\nc", "simms"),
        ("2026-12-25T12:00:00Z", ".github", "frey"),
    ]
    .map(|(at, path, actor)| NeedEntry {
        at: at.to_string(),
        path: path.to_string(),
        actor: actor.to_string(),
    });
    let text = entries.each_ref().map(encode_need_line).join("\n") + "\n";
    let log = parse_need_log(&text);
    assert_eq!(log.entries, entries);
    assert_eq!(log.unreadable, 0);
}
