use super::set_from_value::set_from_value;
use super::{StoreError, StoreErrorKind};
use crate::sets::LandingSet;

pub(crate) fn decode_set(bytes: &[u8]) -> Result<LandingSet, StoreError> {
    serde_json::from_slice(bytes)
        .map_err(|error| error.to_string())
        .and_then(|value| set_from_value(&value))
        .map_err(|reason| StoreError {
            kind: StoreErrorKind::Torn,
            reason,
        })
}
