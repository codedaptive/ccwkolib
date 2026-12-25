use super::{StoreError, StoreErrorKind};

pub(crate) fn refuse_foreign_record(id: &str, saved_id: Option<String>) -> Result<(), StoreError> {
    match saved_id.filter(|saved| saved != id) {
        Some(other) => Err(StoreError {
            kind: StoreErrorKind::Access,
            reason: format!("foreign-record: {id} holds {other}, not {id}"),
        }),
        None => Ok(()),
    }
}
