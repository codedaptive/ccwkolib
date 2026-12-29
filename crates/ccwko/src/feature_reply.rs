use crate::{answer_reply, Reply};
use ccwkolib::{state_name, Answer, FeatureChild, FeatureReport};
use serde_json::{json, Value};

pub(crate) fn feature_reply(answer: Answer<FeatureReport>, parent: &str) -> Reply {
    answer_reply(answer, &format!("work order {parent}"), |report| {
        json!({
            "ok": true,
            "parent": report.parent,
            "children": report.children.iter().map(child_value).collect::<Vec<_>>(),
            "parent_ready": report.parent_ready,
        })
    })
}

fn child_value(child: &FeatureChild) -> Value {
    json!({
        "id": child.id,
        "group": child.group,
        "state": state_name(child.state),
        "attempt_of": child.attempt_of,
        "dependencies": child.dependencies,
        "unmet_dependencies": child.unmet_dependencies,
        "cleanup_pending": child.cleanup_pending,
    })
}
