use super::Policy;
use crate::lifecycle::Refusal;

pub fn requirements_for<'a>(
    policy: &'a Policy,
    transition: &str,
    parent: &str,
) -> Result<&'a [String], Refusal> {
    let Some(rules) = policy.transitions.get(transition) else {
        return Err(Refusal {
            rule: "transition-unknown".into(),
            reason: format!("the policy names no transition {transition:?}"),
        });
    };
    Ok(rules.parents.get(parent).unwrap_or(&rules.default))
}
