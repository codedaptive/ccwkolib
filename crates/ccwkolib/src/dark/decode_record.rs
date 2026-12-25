use super::record_from_value::record_from_value;
use super::{StoreError, StoreErrorKind};
use crate::lifecycle::WorkOrder;

pub(crate) fn decode_record(bytes: &[u8]) -> Result<WorkOrder, StoreError> {
    serde_json::from_slice(bytes)
        .map_err(|error| error.to_string())
        .and_then(|value| record_from_value(&value))
        .map_err(|reason| StoreError {
            kind: StoreErrorKind::Torn,
            reason,
        })
}
