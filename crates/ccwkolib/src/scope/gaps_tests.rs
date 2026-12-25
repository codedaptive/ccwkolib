use super::{gaps, NeedEntry};

fn entries(paths: &[&str]) -> Vec<NeedEntry> {
    paths.iter().map(|path| NeedEntry { at: "time".into(), path: (*path).into(), actor: "actor".into() }).collect()
}

#[test]
fn gaps_exclude_declared() {
    assert_eq!(gaps(&["a".into(), "b".into()], &entries(&["b", "c"])), vec!["c"]);
}

#[test]
fn gaps_keep_need_order() {
    assert_eq!(gaps(&[], &entries(&["z", "a", "m"])), vec!["z", "a", "m"]);
}

#[test]
fn gaps_list_repeat_need_once() {
    assert_eq!(gaps(&["c".into()], &entries(&["b", "a", "b", "c", "a"])), vec!["b", "a"]);
}
