use super::clean_path;

#[test]
fn clean_path_as_is() {
    assert_eq!(clean_path("crates/gitio"), Ok("crates/gitio".to_string()));
}

#[test]
fn trailing_slash_removed() {
    assert_eq!(clean_path("crates/gitio/"), Ok("crates/gitio".to_string()));
}

#[test]
fn line_break_refused() {
    for path in ["crates/a\nb", "crates/a\rb"] {
        let refusal = clean_path(path).unwrap_err();
        assert_eq!(refusal.path, path);
        assert!(refusal.reason.contains("line break"), "{}", refusal.reason);
    }
}

#[test]
fn parent_component_refused() {
    for path in ["../x", "a/../b", "a/./b", "a//b", "/abs", ""] {
        let refusal = clean_path(path).unwrap_err();
        assert_eq!(refusal.path, path);
        assert!(
            refusal
                .reason
                .contains(r#"has a ".", ".." or empty component"#),
            "{path:?}: {}",
            refusal.reason
        );
    }
}

#[test]
fn dot_name_kept() {
    assert_eq!(clean_path(".github/"), Ok(".github".to_string()));
}
