use crate::{answer_reply, Reply, SetAction};
use ccwkolib::{
    ledger_set_end, ledger_set_members, ledger_set_name, set_members_value, set_value, Answer,
    FileStore, LandingSet, Ledger,
};
use serde_json::json;

pub(crate) fn set_reply(ledger: &mut Ledger<FileStore>, action: SetAction) -> Reply {
    match action {
        SetAction::SetName { name, members, at } => {
            changed_set_reply(ledger_set_name(ledger, &name, &members, &at), &name)
        }
        SetAction::SetEnd { name, at } => {
            changed_set_reply(ledger_set_end(ledger, &name, &at), &name)
        }
        SetAction::ListSet { name } => {
            let answer = ledger_set_members(ledger, &name);
            answer_reply(answer, &format!("set {name}"), |(set, members)| {
                let mut body = set_members_value(&set, &members);
                body["ok"] = json!(true);
                body
            })
        }
    }
}

fn changed_set_reply(answer: Answer<LandingSet>, name: &str) -> Reply {
    answer_reply(answer, &format!("set {name}"), |set| {
        json!({"ok": true, "set": set_value(&set)})
    })
}
