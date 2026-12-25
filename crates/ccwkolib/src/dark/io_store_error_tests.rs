use super::io_store_error::io_store_error;
use super::StoreErrorKind;
use std::io::{Error, ErrorKind};

#[test]
fn maps_an_io_error_to_a_store_error() {
    let cases = [
        (ErrorKind::PermissionDenied, true, StoreErrorKind::Access),
        (ErrorKind::PermissionDenied, false, StoreErrorKind::Access),
        (ErrorKind::IsADirectory, true, StoreErrorKind::Access),
        (ErrorKind::Other, false, StoreErrorKind::Access),
        (ErrorKind::Other, true, StoreErrorKind::Io),
        (ErrorKind::StorageFull, true, StoreErrorKind::Io),
    ];
    for (io_kind, writing, expected) in cases {
        let error = io_store_error(&Error::new(io_kind, "text"), writing);
        assert_eq!(error.kind, expected, "{io_kind:?}, writing {writing}");
        assert_eq!(error.reason, "text", "{io_kind:?}, writing {writing}");
    }
}
