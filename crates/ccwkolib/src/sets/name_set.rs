use super::{set_holding, LandingSet, SetMember};
use crate::lifecycle::{check_id, check_time, Refusal};
use std::collections::BTreeMap;

pub fn name_set(
    existing: &[LandingSet],
    name: &str,
    members: &[SetMember],
    at: &str,
) -> Result<LandingSet, Refusal> {
    check_id(name)?;
    check_time(at)?;
    if members.len() < 2 {
        return Err(Refusal {
            rule: "set-too-small".to_string(),
            reason: format!("the set {name:?} needs at least two members"),
        });
    }
    refuse_case_clash(existing, name)?;
    if existing.iter().any(|set| set.name == name && set.ended_at.is_none()) {
        return Err(Refusal {
            rule: "set-open".to_string(),
            reason: format!("the set {name:?} has not ended"),
        });
    }
    for set in existing.iter().filter(|set| set.name != name) {
        if let Some(member) = members
            .iter()
            .find(|member| set_holding(std::slice::from_ref(set), &member.group).is_some())
        {
            return Err(Refusal {
                rule: "group-in-other-set".to_string(),
                reason: format!("the group {:?} is in the set {:?}", member.group, set.name),
            });
        }
    }
    Ok(LandingSet {
        name: name.to_string(),
        members: members
            .iter()
            .map(|member| SetMember {
                released_at: None,
                ..member.clone()
            })
            .collect(),
        named_at: at.to_string(),
        squashed: BTreeMap::new(),
        ended_at: None,
    })
}

fn refuse_case_clash(existing: &[LandingSet], name: &str) -> Result<(), Refusal> {
    if existing.iter().any(|set| set.name == name) {
        return Ok(());
    }
    match existing.iter().find(|set| set.name.eq_ignore_ascii_case(name)) {
        Some(set) => Err(Refusal {
            rule: "id-clash".to_string(),
            reason: format!("name {name:?} differs only in case from set {:?}", set.name),
        }),
        None => Ok(()),
    }
}
