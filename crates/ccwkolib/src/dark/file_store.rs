use super::{StoreError, StoreErrorKind};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Creation {
    ExistingOnly,
    IfMissing,
}

#[derive(Debug)]
pub struct FileStore {
    pub(super) folder: PathBuf,
    pub(super) creation: Creation,
}

impl FileStore {
    pub fn open(folder: impl Into<PathBuf>) -> Result<FileStore, StoreError> {
        let folder = folder.into();
        let problem = match fs::metadata(&folder) {
            Ok(found) if found.is_dir() => {
                return Ok(FileStore {
                    folder,
                    creation: Creation::ExistingOnly,
                });
            }
            Ok(_) => "is not a folder".to_string(),
            Err(error) if error.kind() == ErrorKind::NotFound => "does not exist".to_string(),
            Err(error) => format!("cannot be read: {error}"),
        };
        Err(StoreError {
            kind: StoreErrorKind::Access,
            reason: format!("store {} {problem}", folder.display()),
        })
    }
}
