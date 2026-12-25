use super::LandingSet;

pub fn set_holding<'a>(sets: &'a [LandingSet], group: &str) -> Option<&'a LandingSet> {
    sets.iter().find(|set| {
        set.ended_at.is_none()
            && set
                .members
                .iter()
                .any(|member| member.group == group && member.released_at.is_none())
    })
}
