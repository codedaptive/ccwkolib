use super::io_store_error::io_store_error;
use super::StoreError;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn read_records<T>(
    folder: &Path,
    decode: fn(&[u8]) -> Result<T, StoreError>,
    strict: bool,
) -> Result<Vec<T>, StoreError> {
    let mut names = fs::read_dir(folder)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.file_name()))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|error| io_store_error(&error, false))?;
    names.retain(|name| name.as_encoded_bytes().ends_with(b".json"));
    names.sort();

    let mut records = Vec::new();
    for name in names {
        match fs::read(folder.join(name)) {
            Ok(bytes) if strict => records.push(decode(&bytes)?),
            Ok(bytes) => records.extend(decode(&bytes).ok()),
            Err(error) if !strict && error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(io_store_error(&error, false)),
        }
    }
    Ok(records)
}
