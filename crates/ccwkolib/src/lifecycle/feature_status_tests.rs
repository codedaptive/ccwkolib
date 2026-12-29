use super::cut_tests::{report, request};
use super::{cut, feature_status, CutRequest, FeatureChild, FeatureReport, State};

#[test]
fn feature_status_reports_sorted_direct_children_and_readiness() {
    let order = |id: &str, parent: Option<&str>, dependencies: &[&str], state: State| {
        let request = CutRequest { id: id.into(), parent: parent.map(str::to_string), ..request() };
        let mut order = cut(&[], request, report()).unwrap();
        order.dependencies = dependencies.iter().map(|id| id.to_string()).collect();
        order.state = state;
        order
    };
    let child = |id: &str, state: State, dependencies: &[&str], unmet: &[&str]| FeatureChild {
        id: id.into(),
        group: "lib".into(),
        state,
        attempt_of: None,
        dependencies: dependencies.iter().map(|id| id.to_string()).collect(),
        unmet_dependencies: unmet.iter().map(|id| id.to_string()).collect(),
        cleanup_pending: false,
    };
    let parent = || order("P", None, &[], State::Cut);
    let (closed, open) = (State::Closed, State::Pushed);
    let mut recut = order("A-02", Some("P"), &["B"], closed);
    recut.attempt_of = Some("A-01".into());
    for (label, orders, parent_ready, children) in [
        ("no children", vec![parent()], false, vec![]),
        (
            "withdrawn predecessor is not a dependency",
            vec![
                parent(),
                order("A-01", Some("P"), &["B"], State::Withdrawn),
                recut,
                order("B", Some("P"), &[], closed),
            ],
            true,
            vec![
                child("A-01", State::Withdrawn, &["B"], &[]),
                FeatureChild { attempt_of: Some("A-01".into()), ..child("A-02", closed, &["B"], &[]) },
                child("B", closed, &[], &[]),
            ],
        ),
        (
            "open producer",
            vec![
                order("B", Some("P"), &["A"], closed),
                order("A", Some("P"), &[], open),
                order("grandchild", Some("A"), &[], open),
                order("other", Some("Q"), &[], open),
                parent(),
            ],
            false,
            vec![child("A", open, &[], &[]), child("B", closed, &["A"], &["A"])],
        ),
        (
            "all closed",
            vec![parent(), order("A", Some("P"), &[], closed)],
            true,
            vec![child("A", closed, &[], &[])],
        ),
        (
            "missing producer",
            vec![parent(), order("A", Some("P"), &["gone"], closed)],
            false,
            vec![child("A", closed, &["gone"], &["gone"])],
        ),
        (
            "withdrawn child",
            vec![parent(), order("A", Some("P"), &[], State::Withdrawn)],
            false,
            vec![child("A", State::Withdrawn, &[], &[])],
        ),
        (
            "withdrawn child beside a closed one",
            vec![
                parent(),
                order("C", Some("P"), &[], State::Withdrawn),
                order("B", Some("P"), &[], closed),
            ],
            true,
            vec![child("B", closed, &[], &[]), child("C", State::Withdrawn, &[], &[])],
        ),
        (
            "withdrawn producer",
            vec![
                parent(),
                order("A", Some("P"), &[], State::Withdrawn),
                order("B", Some("P"), &["A"], closed),
            ],
            false,
            vec![child("A", State::Withdrawn, &[], &[]), child("B", closed, &["A"], &["A"])],
        ),
        (
            "unsorted dependencies",
            vec![parent(), order("A", Some("P"), &["z", "y"], closed)],
            false,
            vec![child("A", closed, &["y", "z"], &["y", "z"])],
        ),
    ] {
        let expected = FeatureReport { parent: "P".into(), children, parent_ready };
        assert_eq!(feature_status(&orders, "P"), Ok(expected), "{label}");
    }
    let refused = feature_status(&[parent()], "absent").map_err(|refusal| refusal.rule);
    assert_eq!(refused, Err("not-found".to_string()));
}
