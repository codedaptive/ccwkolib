use super::{Refusal, ResultOutcome};

pub fn parse_result_outcome(text: &str) -> Result<ResultOutcome, Refusal> {
    match text {
        "pass" => Ok(ResultOutcome::Pass),
        "fail" => Ok(ResultOutcome::Fail),
        "held" => Ok(ResultOutcome::Held),
        _ => Err(Refusal {
            rule: "bad-outcome".into(),
            reason: format!("the outcome {text:?} is not pass, fail or held"),
        }),
    }
}
