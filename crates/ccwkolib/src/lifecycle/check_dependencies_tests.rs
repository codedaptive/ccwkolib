use super::check_dependencies::check_dependencies;
use super::cut_tests::{report, request};
use super::{cut, CutRequest, WorkOrder};

#[test]
fn check_dependencies_accepts_only_distinct_existing_siblings() {
    let order = |id: &str, parent: Option<&str>| {
        let request = CutRequest { id: id.into(), parent: parent.map(str::to_string), ..request() };
        cut(&[], request, report()).unwrap()
    };
    let existing: Vec<WorkOrder> =
        vec![order("P", None), order("A", Some("P")), order("B", Some("P")), order("F", Some("Q"))];
    for (label, parent, dependencies, expected) in [
        ("parent only", Some("absent"), vec![], Ok(())),
        ("siblings", Some("P"), vec!["A", "B"], Ok(())),
        ("no parent", None, vec!["A"], Err("bad-dependency")),
        ("absent parent", Some("Q"), vec!["F"], Err("bad-dependency")),
        ("duplicate", Some("P"), vec!["A", "A"], Err("bad-dependency")),
        ("self", Some("P"), vec!["new"], Err("bad-dependency")),
        ("foreign parent", Some("P"), vec!["F"], Err("bad-dependency")),
        ("the parent", Some("P"), vec!["P"], Err("bad-dependency")),
        ("unknown", Some("P"), vec!["absent"], Err("bad-dependency")),
    ] {
        let request = CutRequest {
            parent: parent.map(str::to_string),
            dependencies: dependencies.iter().map(|id| id.to_string()).collect(),
            ..request()
        };
        let outcome = check_dependencies(&existing, &request).map_err(|refusal| refusal.rule);
        assert_eq!(outcome, expected.map_err(str::to_string), "{label}");
    }
}
