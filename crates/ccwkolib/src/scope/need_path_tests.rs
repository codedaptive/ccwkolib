use super::need_path;

#[test]
fn whole_tree_refused() {
    for path in [".", "./", ".//"] {
        let refusal = need_path(path).unwrap_err();
        assert_eq!(refusal.path, path);
        assert!(
            refusal.reason.contains("the whole tree"),
            "{}",
            refusal.reason
        );
    }
}
