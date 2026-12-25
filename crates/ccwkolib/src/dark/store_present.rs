use super::{StoreError, StoreErrorKind};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn store_present(folder: &Path) -> Result<bool, StoreError> {
    let problem = match fs::metadata(folder) {
        Ok(found) if found.is_dir() => return Ok(true),
        Ok(_) => "is not a folder".to_string(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => format!("cannot be read: {error}"),
    };
    Err(StoreError {
        kind: StoreErrorKind::Access,
        reason: format!("store {} {problem}", folder.display()),
    })
}
