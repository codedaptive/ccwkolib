use super::{parse_need_log, NeedEntry, NeedLog};

#[test]
fn torn_need_line_counted() {
    let first = r#"{"time":"2026-12-25T10:00:00Z","path":"needed","actor":"bilby"}"#;
    let second = r#"{"time":"2026-12-25T11:00:00Z","path":"Cargo.toml","actor":"simms"}"#;
    let entries = vec![
        NeedEntry {
            at: "2026-12-25T10:00:00Z".to_string(),
            path: "needed".to_string(),
            actor: "bilby".to_string(),
        },
        NeedEntry {
            at: "2026-12-25T11:00:00Z".to_string(),
            path: "Cargo.toml".to_string(),
            actor: "simms".to_string(),
        },
    ];
    let bad = [
        ("bad JSON", "garbage"),
        ("torn", r#"{"time":"t","path":"needed""#),
        ("text after", r#"{"time":"t","path":"p","actor":"a"} x"#),
        ("time type", r#"{"time":1,"path":"p","actor":"a"}"#),
        ("path type", r#"{"time":"t","path":["p"],"actor":"a"}"#),
        ("actor type", r#"{"time":"t","path":"p","actor":null}"#),
        ("missing", r#"{"time":"t","path":"p"}"#),
        ("extra", r#"{"time":"t","path":"p","actor":"a","gap":true}"#),
        (
            "repeated",
            r#"{"time":"t","path":"p","actor":"a","path":"p"}"#,
        ),
        (
            "repeated, one missing",
            r#"{"time":"t","path":"p","path":"p"}"#,
        ),
        ("not an object", r#"["time","path","actor"]"#),
    ];
    for (name, line) in bad {
        let log = parse_need_log(&format!("{first}\n{line}\n{second}\n"));
        assert_eq!(log.entries, entries, "{name}");
        assert_eq!(log.unreadable, 1, "{name}");
    }
    let whole = NeedLog {
        entries: entries.clone(),
        unreadable: 0,
    };
    let torn = NeedLog {
        entries: entries[..1].to_vec(),
        unreadable: 1,
    };
    for (name, text, expected) in [
        ("empty", String::new(), NeedLog::default()),
        (
            "good and blank",
            format!("\n  \t\n{first}\n{second}\n\n"),
            whole.clone(),
        ),
        ("whole tail", format!("{first}\n{second}"), whole),
        ("torn tail", format!("{first}\n{{\"time\":\"2026"), torn),
    ] {
        assert_eq!(parse_need_log(&text), expected, "{name}");
    }
}
