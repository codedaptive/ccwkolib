use crate::read_text::read_text;
use crate::{answer_reply, Reply};
use ccwkolib::{
    evaluate_policy, evaluation_value, ledger_evaluate, ledger_open, Answer, EvaluationRequest,
    FileStore, Revisions, Settings,
};
use serde_json::{json, Value};

pub(crate) fn evaluate_reply(
    settings: Settings,
    order: Option<String>,
    transition: String,
    parent: String,
    scope: String,
    revisions: Revisions,
    (policy, results): (String, Option<String>),
) -> Reply {
    let policy = match read_text("--policy", &policy) {
        Ok(text) => text,
        Err(reply) => return reply,
    };
    let results = match results.as_deref().map(|path| read_text("--results", path)).transpose() {
        Ok(text) => text,
        Err(reply) => return reply,
    };
    let request = EvaluationRequest { transition, parent, scope, revisions, policy, results };
    let success = |state, evaluation| {
        let mut body = evaluation_value(&request, state, &evaluation);
        body["ok"] = json!(true);
        body
    };
    let Some(id) = order else {
        let answer = evaluate_policy(&request, &[]).map_or_else(Answer::Refused, Answer::Done);
        return answer_reply(answer, "", |evaluation| success(None, evaluation));
    };
    match ledger_open(&settings, |folder| FileStore::open(folder)) {
        Answer::Done(ledger) => answer_reply(
            ledger_evaluate(&ledger, &id, &request),
            &format!("work order {id}"),
            |(state, evaluation)| success(Some(state), evaluation),
        ),
        failed => answer_reply(failed, "", |_| Value::Null),
    }
}
