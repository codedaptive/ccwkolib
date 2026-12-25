use super::{Answer, Ledger, Store, StoreError};
use crate::lifecycle::{apply, check_id, Report, Step, WorkOrder};
use crate::sets::{check_join_set, release_member, LandingSet};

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
                let sets = store.read_sets()?;
                let records = match set.as_deref().and_then(|name| sets.iter().find(|named| named.name == name)) {
                    Some(named) => read_partner_chains(store, &order, named)?,
                    None => Vec::new(),
                };
                if let Err(refusal) = check_join_set(&sets, &order, set.as_deref(), &records) {
                    return Ok(Answer::Refused(refusal));
                }
            }
            if updated != order {
                store.write(&updated)?;
            }
            if matches!(step, Step::Close { .. } | Step::Withdraw { .. }) {
                release_members(store, &order, &report.at)?;
            }
            Ok(Answer::Done(updated))
        })
        .flatten()
        .unwrap_or_else(Answer::StoreFailed)
}

fn read_partner_chains(store: &impl Store, order: &WorkOrder, set: &LandingSet) -> Result<Vec<WorkOrder>, StoreError> {
    let mut records: Vec<WorkOrder> = Vec::new();
    for partner in order.partners.iter().filter(|partner| {
        !set.members.iter().any(|member| {
            member.group == partner.group && partner.work_order.as_deref() == Some(member.work_order.as_str())
        })
    }) {
        let mut next = partner.work_order.clone();
        while let Some(id) = next.filter(|id| records.iter().all(|record| record.id != *id)) {
            let Some(record) = store.read(&id)? else {
                break;
            };
            next = record.attempt_of.clone();
            records.push(record);
        }
    }
    Ok(records)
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
