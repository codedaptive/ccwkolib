use super::{evaluate_policy, ledger_read, Answer, EvaluationRequest, Ledger, Store};
use crate::lifecycle::State;
use crate::promotion::Evaluation;

pub fn ledger_evaluate<S: Store>(
    ledger: &Ledger<S>,
    id: &str,
    request: &EvaluationRequest,
) -> Answer<(State, Evaluation)> {
    match ledger_read(ledger, id) {
        Answer::Done(order) => match evaluate_policy(request, &order.results) {
            Ok(evaluation) => Answer::Done((order.state, evaluation)),
            Err(refusal) => Answer::Refused(refusal),
        },
        Answer::Disabled => Answer::Disabled,
        Answer::Refused(refusal) => Answer::Refused(refusal),
        Answer::NotFound => Answer::NotFound,
        Answer::StoreFailed(error) => Answer::StoreFailed(error),
    }
}
