use super::set_value::set_value;
use crate::sets::LandingSet;

pub(crate) fn encode_set(set: &LandingSet) -> Vec<u8> {
    format!("{:#}\n", set_value(set)).into_bytes()
}
