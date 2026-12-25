use super::LandingSet;
use crate::lifecycle::{Refusal, WorkOrder};
use std::collections::BTreeSet;

pub fn check_join_set(
    sets: &[LandingSet],
    order: &WorkOrder,
    named: Option<&str>,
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
    Ok(())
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
