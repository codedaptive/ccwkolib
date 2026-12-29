use std::collections::BTreeSet;

use super::{CutRequest, Refusal, WorkOrder};

pub(crate) fn check_dependencies(
    existing: &[WorkOrder],
    request: &CutRequest,
) -> Result<(), Refusal> {
    if request.dependencies.is_empty() {
        return Ok(());
    }
    let parent = request
        .parent
        .as_deref()
        .filter(|parent| existing.iter().any(|order| order.id == *parent))
        .ok_or_else(|| bad_dependency("dependencies need an existing parent".into()))?;
    let mut seen = BTreeSet::new();
    for id in &request.dependencies {
        let sibling = existing
            .iter()
            .any(|order| order.id == *id && order.parent.as_deref() == Some(parent));
        if !sibling || !seen.insert(id) {
            let reason = format!("dependency {id:?} is not a distinct existing child of {parent:?}");
            return Err(bad_dependency(reason));
        }
    }
    Ok(())
}

fn bad_dependency(reason: String) -> Refusal {
    Refusal {
        rule: "bad-dependency".into(),
        reason,
    }
}
