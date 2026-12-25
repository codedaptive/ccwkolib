use super::store_present::store_present;
use super::StoreError;
use std::path::PathBuf;

#[derive(Debug)]
pub struct FileStore {
    pub(super) folder: PathBuf,
}

impl FileStore {
    pub fn open(folder: impl Into<PathBuf>) -> Result<FileStore, StoreError> {
        let folder = folder.into();
        store_present(&folder)?;
        Ok(FileStore { folder })
    }
}
