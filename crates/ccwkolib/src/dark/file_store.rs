use super::io_store_error::io_store_error;
use super::StoreError;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;

#[derive(Debug)]
pub struct FileStore {
    pub(super) folder: PathBuf,
}

impl FileStore {
    pub fn open(folder: impl Into<PathBuf>) -> Result<FileStore, StoreError> {
        let folder = folder.into();
        fs::create_dir_all(&folder)
            .and_then(|()| {
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(false)
                    .open(folder.join(".lock"))
            })
            .map_err(|error| io_store_error(&error, true))?;
        Ok(FileStore { folder })
    }
}
