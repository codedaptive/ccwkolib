use crate::lifecycle::State;

pub fn state_name(state: State) -> &'static str {
    match state {
        State::Cut => "cut",
        State::Joined => "joined",
        State::ZoneTested => "zone_tested",
        State::Pushed => "pushed",
        State::Closed => "closed",
        State::Withdrawn => "withdrawn",
    }
}
