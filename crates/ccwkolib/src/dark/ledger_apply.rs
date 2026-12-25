use super::{Answer, Ledger, Store, StoreError};
use crate::lifecycle::{apply, check_id, Report, Step, WorkOrder};
use crate::sets::{check_join_set, release_member};

pub fn ledger_apply<S: Store>(
    ledger: &mut Ledger<S>,
    id: &str,
    step: Step,
    report: Report,
) -> Answer<WorkOrder> {
    let Ledger::Enabled(store) = ledger else {
        return Answer::Disabled;
    };
    if let Err(refusal) = check_id(id) {
        return Answer::Refused(refusal);
    }
    store
        .hold(|store| {
            let Some(order) = store.read(id)? else {
                return Ok(Answer::NotFound);
            };
            let updated = match apply(&order, step.clone(), report.clone()) {
                Ok(updated) => updated,
                Err(refusal) => return Ok(Answer::Refused(refusal)),
            };
            if let Step::Join { set, .. } = &step {
                if let Err(refusal) = check_join_set(&store.read_sets()?, &order, set.as_deref()) {
                    return Ok(Answer::Refused(refusal));
                }
            }
            if updated != order {
                store.write(&updated)?;
            }
            if matches!(step, Step::Close { .. }) {
                release_members(store, &order, &report.at)?;
            }
            Ok(Answer::Done(updated))
        })
        .flatten()
        .unwrap_or_else(Answer::StoreFailed)
}

fn release_members(store: &mut impl Store, order: &WorkOrder, at: &str) -> Result<(), StoreError> {
    for set in store.read_sets()? {
        if set.members.iter().any(|member| {
            member.group == order.group
                && member.work_order == order.id
                && member.released_at.is_none()
        }) {
            store.write_set(&release_member(&set, &order.group, &order.id, at))?;
        }
    }
    Ok(())
}
