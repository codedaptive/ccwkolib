use super::file_store::Creation;
use super::{FileStore, StoreError};
use std::path::PathBuf;

impl FileStore {
    pub fn create(folder: impl Into<PathBuf>) -> Result<FileStore, StoreError> {
        Ok(FileStore {
            folder: folder.into(),
            creation: Creation::IfMissing,
        })
    }
}
