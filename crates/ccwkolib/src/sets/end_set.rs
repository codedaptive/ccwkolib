use super::LandingSet;
use crate::lifecycle::{check_time, Refusal};

pub fn end_set(set: &LandingSet, at: &str) -> Result<LandingSet, Refusal> {
    check_time(at)?;
    let mut ended = set.clone();
    if ended.ended_at.is_some() {
        return Ok(ended);
    }
    for member in &mut ended.members {
        member.released_at.get_or_insert_with(|| at.to_string());
    }
    ended.ended_at = Some(at.to_string());
    Ok(ended)
}
