use crate::{answer_reply, Action, Invocation, Reply};
use ccwkolib::{
    ledger_apply, ledger_cut, ledger_fail_landing, ledger_failures, ledger_list, ledger_need,
    ledger_open, ledger_read, open_order_value, record_value, Answer, FileStore, Ledger, Mode,
    Report, Settings, Step, WorkOrder,
};
use serde_json::{json, Value};

pub fn run_invocation(invocation: Invocation) -> Reply {
    let settings = Settings { mode: Mode::On, store: invocation.store };
    let creates = matches!(invocation.action, Action::Cut { .. });
    let opened = ledger_open(&settings, |folder| {
        if creates {
            FileStore::create(folder)
        } else {
            FileStore::open(folder)
        }
    });
    match opened {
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
        Action::Join { id, revision, report } => {
            step_reply(ledger, &id, Step::Join { revision, set: None }, report)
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
        Action::Show { id } => record_reply(ledger_read(ledger, &id), &id),
        Action::List => answer_reply(ledger_list(ledger), "", |orders| {
            orders_value(orders.iter().map(open_order_value).collect())
        }),
        Action::Failures => answer_reply(ledger_failures(ledger), "", |orders| {
            orders_value(orders.iter().map(record_value).collect())
        }),
    }
}

fn step_reply(ledger: &mut Ledger<FileStore>, id: &str, step: Step, report: Report) -> Reply {
    record_reply(ledger_apply(ledger, id, step, report), id)
}

fn record_reply(answer: Answer<WorkOrder>, id: &str) -> Reply {
    answer_reply(answer, id, |order| {
        json!({"ok": true, "record": record_value(&order)})
    })
}

fn orders_value(orders: Vec<Value>) -> Value {
    json!({"ok": true, "orders": orders})
}
