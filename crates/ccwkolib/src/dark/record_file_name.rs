use super::{StoreError, StoreErrorKind};
use crate::lifecycle::check_id;

pub(crate) fn record_file_name(id: &str) -> Result<String, StoreError> {
    check_id(id)
        .map(|()| format!("{id}.json"))
        .map_err(|refusal| StoreError {
            kind: StoreErrorKind::Access,
            reason: format!("bad-id: {}", refusal.reason),
        })
}
