use super::LandingSet;

pub fn release_member(set: &LandingSet, group: &str, work_order: &str, at: &str) -> LandingSet {
    let mut updated = set.clone();
    for member in &mut updated.members {
        if member.group == group && member.work_order == work_order {
            member.released_at.get_or_insert_with(|| at.to_string());
        }
    }
    if updated.members.iter().all(|member| member.released_at.is_some()) {
        updated.ended_at.get_or_insert_with(|| at.to_string());
    }
    updated
}
