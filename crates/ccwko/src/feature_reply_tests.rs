use crate::feature_reply::feature_reply;
use ccwkolib::{Answer, FeatureChild, FeatureReport, State};
use serde_json::json;

#[test]
fn feature_returns_child_status_even_when_not_ready() {
    let report = FeatureReport {
        parent: "P".into(),
        parent_ready: false,
        children: vec![
            FeatureChild {
                id: "A".into(), group: "lib".into(), state: State::Closed,
                attempt_of: None,
                dependencies: vec![], unmet_dependencies: vec![], cleanup_pending: true,
            },
            FeatureChild {
                id: "B".into(), group: "web".into(), state: State::ZoneTested,
                attempt_of: Some("web-prior".into()),
                dependencies: vec!["A".into()], unmet_dependencies: vec![], cleanup_pending: false,
            },
        ],
    };
    let reply = feature_reply(Answer::Done(report), "P");
    assert_eq!(reply.code, 0);
    assert_eq!(reply.body, json!({
        "ok": true, "parent": "P", "parent_ready": false,
        "children": [
            {"id": "A", "group": "lib", "state": "closed", "attempt_of": null,
             "dependencies": [], "unmet_dependencies": [], "cleanup_pending": true},
            {"id": "B", "group": "web", "state": "zone_tested", "attempt_of": "web-prior",
             "dependencies": ["A"], "unmet_dependencies": [], "cleanup_pending": false}
        ]
    }));
}
