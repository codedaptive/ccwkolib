use super::io_store_error::io_store_error;
use super::record_file_name::record_file_name;
use super::StoreError;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn read_record<T>(
    folder: &Path,
    id: &str,
    decode: fn(&[u8]) -> Result<T, StoreError>,
) -> Result<Option<T>, StoreError> {
    let Ok(name) = record_file_name(id) else {
        return Ok(None);
    };
    match fs::read(folder.join(name)) {
        Ok(bytes) => decode(&bytes).map(Some),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_store_error(&error, false)),
    }
}
