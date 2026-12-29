use super::check_cut_request::{check_cut_request, CheckedCut};
use super::cut_tests::{report, request};
use super::{CutRequest, Report};

#[test]
fn check_cut_request_applies_each_rule() {
    let texts = |goal: Option<&str>, done: Option<&str>| CutRequest {
        goal: goal.map(str::to_string),
        done_when: done.map(str::to_string),
        ..request()
    };
    let paths = |paths: &[&str]| CutRequest {
        declared_paths: paths.iter().map(|path| path.to_string()).collect(),
        ..request()
    };
    let checked = |paths: &[&str]| CheckedCut {
        goal: "goal".into(),
        done_when: "done".into(),
        declared_paths: paths.iter().map(|path| path.to_string()).collect(),
    };
    for (label, request, report, expected) in [
        ("no actor", request(), Report { actor: " ".into(), ..report() }, Err("evidence-missing")),
        ("bad time", request(), Report { at: "yesterday".into(), ..report() }, Err("bad-time")),
        ("bad id", CutRequest { id: ".hidden".into(), ..request() }, report(), Err("bad-id")),
        ("bad parent without edges", CutRequest { parent: Some("a/b".into()), ..request() }, report(), Ok(checked(&[]))),
        ("bad parent with edges", CutRequest { parent: Some("a/b".into()), dependencies: vec!["A".into()], ..request() }, report(), Err("bad-id")),
        ("bad dependency id", CutRequest { parent: Some("P".into()), dependencies: vec!["a/b".into()], ..request() }, report(), Err("bad-id")),
        ("no goal", texts(None, Some("done")), report(), Err("missing-goal-or-done")),
        ("empty goal", texts(Some(""), Some("done")), report(), Err("missing-goal-or-done")),
        ("blank goal", texts(Some("  "), Some("done")), report(), Err("missing-goal-or-done")),
        ("no done", texts(Some("goal"), None), report(), Err("missing-goal-or-done")),
        ("empty done", texts(Some("goal"), Some("")), report(), Err("missing-goal-or-done")),
        ("blank done", texts(Some("goal"), Some("  ")), report(), Err("missing-goal-or-done")),
        ("bad path", paths(&["crates/a", "../b"]), report(), Err("bad-path")),
        ("no paths", request(), report(), Ok(checked(&[]))),
        ("paths cleaned", paths(&["crates/a/", "docs", "crates/a"]), report(), Ok(checked(&["crates/a", "docs"]))),
    ] {
        let outcome = check_cut_request(&request, &report).map_err(|refusal| refusal.rule);
        assert_eq!(outcome, expected.map_err(str::to_string), "{label}");
    }
}
