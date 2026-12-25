use super::{check_paths, clean_path, need_path};

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

#[test]
fn dedupe_keeps_first_and_order() {
    let given = owned(&["b", "a/", "a"]);
    assert_eq!(check_paths(&given, clean_path), Ok(owned(&["b", "a"])));
    let given = owned(&["a", "b/c", "d/"]);
    assert_eq!(
        check_paths(&given, clean_path),
        Ok(owned(&["a", "b/c", "d"]))
    );
}

#[test]
fn empty_call_refused() {
    let refusals = check_paths(&[], clean_path).unwrap_err();
    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0].path, "");
    assert!(
        refusals[0].reason.contains("no path"),
        "{}",
        refusals[0].reason
    );
}

#[test]
fn every_refusal_reported() {
    let given = owned(&["../x", "a", ".", "b", "a/", "../x"]);
    let refusals = check_paths(&given, need_path).unwrap_err();
    let refused: Vec<&str> = refusals
        .iter()
        .map(|refusal| refusal.path.as_str())
        .collect();
    assert_eq!(refused, ["../x", "."]);
}
