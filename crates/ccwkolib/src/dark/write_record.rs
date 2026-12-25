use super::io_store_error::io_store_error;
use super::record_file_name::record_file_name;
use super::refuse_foreign_record::refuse_foreign_record;
use super::StoreError;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write_record(
    folder: &Path,
    id: &str,
    saved_id: Option<String>,
    bytes: &[u8],
) -> Result<(), StoreError> {
    let name = record_file_name(id)?;
    refuse_foreign_record(id, saved_id)?;
    let number = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    let temp = folder.join(format!("{name}.{}.{number}.tmp", process::id()));
    replace_file(folder, &temp, &name, bytes).map_err(|error| {
        let _ = fs::remove_file(&temp);
        io_store_error(&error, true)
    })
}

fn replace_file(folder: &Path, temp: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(temp, folder.join(name))?;
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}
