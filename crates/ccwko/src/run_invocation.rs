use crate::correction_reply::correction_reply;
use crate::evaluate_reply::evaluate_reply;
use crate::feature_reply::feature_reply;
use crate::set_reply::set_reply;
use crate::{answer_reply, Action, Invocation, Reply};
use ccwkolib::{
    ledger_add_dependency, ledger_apply, ledger_cleanup_pending, ledger_cleanup_resolved, ledger_cut,
    ledger_fail_landing, ledger_failures, ledger_feature, ledger_list, ledger_need, ledger_open,
    ledger_read, ledger_result, open_order_value, parse_result_outcome, record_value, Answer,
    FileStore, Ledger, Mode, PendingCleanup, PromotionResult, Report, Revisions, Settings, Step,
    WorkOrder,
};
use serde_json::{json, Value};

pub fn run_invocation(invocation: Invocation) -> Reply {
    if let Action::Correction { input } = invocation.action {
        return correction_reply(&input);
    }
    let settings = Settings { mode: Mode::On, store: invocation.store };
    if let Action::Evaluate {
        transition, parent, scope, revision, revision_of, policy, results, order,
    } = invocation.action {
        return evaluate_reply(
            settings, order, transition, parent, scope,
            Revisions { default: revision, by_name: revision_of.into_iter().collect() },
            (policy, results),
        );
    }
    match ledger_open(&settings, |folder| FileStore::open(folder)) {
        Answer::Done(mut ledger) => run_action(&mut ledger, invocation.action),
        failed => answer_reply(failed, "", |_| Value::Null),
    }
}

fn run_action(ledger: &mut Ledger<FileStore>, action: Action) -> Reply {
    match action {
        Action::Cut { request, report } => {
            let id = request.id.clone();
            record_reply(ledger_cut(ledger, request, report), &id)
        }
        Action::Join { id, revision, set, report } => {
            step_reply(ledger, &id, Step::Join { revision, set }, report)
        }
        Action::ZoneTestPass { id, revision, outcome, report } => {
            step_reply(ledger, &id, Step::ZoneTestPass { revision, outcome }, report)
        }
        Action::PushVerified { id, pushed, remote, report } => {
            step_reply(ledger, &id, Step::PushVerified { pushed, remote }, report)
        }
        Action::Close { id, removal, report } => {
            step_reply(ledger, &id, Step::Close { removal }, report)
        }
        Action::Withdraw { id, reason, report } => {
            step_reply(ledger, &id, Step::Withdraw { reason }, report)
        }
        Action::Need { id, paths, report } => {
            record_reply(ledger_need(ledger, &id, &paths, report), &id)
        }
        Action::FailLanding { id, detail, report } => {
            record_reply(ledger_fail_landing(ledger, &id, detail, report), &id)
        }
        Action::Result { id, result_id, name, outcome, revision, scope, supersedes, report } => {
            let outcome = match parse_result_outcome(&outcome) {
                Ok(outcome) => outcome,
                Err(refusal) => return record_reply(Answer::Refused(refusal), &id),
            };
            let result = PromotionResult {
                id: result_id, name, outcome, revision, scope, supersedes,
                at: report.at, actor: report.actor, evidence: report.evidence,
            };
            record_reply(ledger_result(ledger, &id, result), &id)
        }
        Action::Evaluate { .. } | Action::Correction { .. } => {
            unreachable!("evaluate and correction are dispatched before opening the store")
        }
        Action::Feature { parent } => feature_reply(ledger_feature(ledger, &parent), &parent),
        Action::AddDependency { consumer, producer, report } => {
            record_reply(ledger_add_dependency(ledger, &consumer, &producer, report), &consumer)
        }
        Action::CleanupPending => answer_reply(ledger_cleanup_pending(ledger), "", |pending| {
            json!({"ok": true, "pending": pending.iter().map(pending_value).collect::<Vec<_>>()})
        }),
        Action::CleanupResolved { id, report } => {
            record_reply(ledger_cleanup_resolved(ledger, &id, report), &id)
        }
        Action::Show { id } => record_reply(ledger_read(ledger, &id), &id),
        Action::List => answer_reply(ledger_list(ledger), "", |orders| {
            orders_value(orders.iter().map(open_order_value).collect())
        }),
        Action::Failures => answer_reply(ledger_failures(ledger), "", |orders| {
            orders_value(orders.iter().map(record_value).collect())
        }),
        Action::Set(set) => set_reply(ledger, set),
    }
}

fn step_reply(ledger: &mut Ledger<FileStore>, id: &str, step: Step, report: Report) -> Reply {
    record_reply(ledger_apply(ledger, id, step, report), id)
}

fn record_reply(answer: Answer<WorkOrder>, id: &str) -> Reply {
    answer_reply(answer, &format!("work order {id}"), |order| {
        json!({"ok": true, "record": record_value(&order)})
    })
}

fn pending_value(item: &PendingCleanup) -> Value {
    json!({"id": item.id, "group": item.group, "error": item.error})
}

fn orders_value(orders: Vec<Value>) -> Value {
    json!({"ok": true, "orders": orders})
}
