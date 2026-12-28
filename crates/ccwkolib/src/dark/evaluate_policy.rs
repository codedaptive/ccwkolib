use super::{decode_results, EvaluationRequest};
use crate::lifecycle::{PromotionResult, Refusal};
use crate::promotion::{combine_results, decode_policy, evaluate, requirements_for, Evaluation};

pub fn evaluate_policy(
    request: &EvaluationRequest,
    stored: &[PromotionResult],
) -> Result<Evaluation, Refusal> {
    let policy = decode_policy(&request.policy)?;
    let requirements = requirements_for(&policy, &request.transition, &request.parent)?;
    let given = request.results.as_deref().map(decode_results).transpose()?;
    Ok(evaluate(
        requirements,
        &policy.reporters,
        &request.revisions,
        &request.scope,
        &combine_results(stored, given.unwrap_or_default())?,
    ))
}
