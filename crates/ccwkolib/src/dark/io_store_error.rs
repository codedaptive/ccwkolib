use super::{StoreError, StoreErrorKind};
use std::io::{Error, ErrorKind};

pub(crate) fn io_store_error(error: &Error, writing: bool) -> StoreError {
    let kind = match error.kind() {
        ErrorKind::PermissionDenied | ErrorKind::IsADirectory => StoreErrorKind::Access,
        _ if writing => StoreErrorKind::Io,
        _ => StoreErrorKind::Access,
    };
    StoreError {
        kind,
        reason: error.to_string(),
    }
}
