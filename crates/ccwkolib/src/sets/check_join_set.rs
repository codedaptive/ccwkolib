use super::LandingSet;
use crate::lifecycle::{Refusal, WorkOrder};
use std::collections::BTreeSet;

pub fn check_join_set(
    sets: &[LandingSet],
    order: &WorkOrder,
    named: Option<&str>,
    records: &[WorkOrder],
) -> Result<(), Refusal> {
    let Some(name) = named else {
        return match sets.iter().find(|set| lists(set, order)) {
            Some(set) => Err(mismatch(format!(
                "work order {:?} is in the set {:?} and the join does not name it",
                order.id, set.name
            ))),
            None => Ok(()),
        };
    };
    let Some(set) = sets.iter().find(|set| set.name == name) else {
        return Err(mismatch(format!("there is no set {name:?}")));
    };
    if set.ended_at.is_some() {
        return Err(Refusal {
            rule: "set-ended".to_string(),
            reason: format!("the set {name:?} has ended"),
        });
    }
    if !lists(set, order) {
        return Err(mismatch(format!(
            "the set {name:?} does not list work order {:?}",
            order.id
        )));
    }
    if other_groups(set, order) != order.partners.iter().map(|partner| partner.group.as_str()).collect() {
        return Err(mismatch(format!(
            "the other members of the set {name:?} are not the partners of work order {:?}",
            order.id
        )));
    }
    check_partner_orders(set, order, records)
}

fn check_partner_orders(set: &LandingSet, order: &WorkOrder, records: &[WorkOrder]) -> Result<(), Refusal> {
    for partner in &order.partners {
        let Some(w) = &partner.work_order else {
            continue;
        };
        for m in set.members.iter().filter(|member| member.group == partner.group) {
            if *w != m.work_order && !succeeds(w, &m.work_order, &partner.group, records) {
                return Err(mismatch(format!(
                    "partner work order {w:?} of group {:?} is not work order {:?} or a successor of it",
                    partner.group, m.work_order
                )));
            }
        }
    }
    Ok(())
}

fn succeeds(id: &str, ancestor: &str, group: &str, records: &[WorkOrder]) -> bool {
    let mut current = id;
    for _ in records {
        let Some(previous) = records
            .iter()
            .find(|record| record.id == current && record.group == group)
            .and_then(|record| record.attempt_of.as_deref())
        else {
            return false;
        };
        if previous == ancestor {
            return true;
        }
        current = previous;
    }
    false
}

fn lists(set: &LandingSet, order: &WorkOrder) -> bool {
    set.members
        .iter()
        .any(|member| member.group == order.group && member.work_order == order.id)
}

fn other_groups<'a>(set: &'a LandingSet, order: &WorkOrder) -> BTreeSet<&'a str> {
    set.members
        .iter()
        .map(|member| member.group.as_str())
        .filter(|group| *group != order.group)
        .collect()
}

fn mismatch(reason: String) -> Refusal {
    Refusal {
        rule: "set-mismatch".to_string(),
        reason,
    }
}
