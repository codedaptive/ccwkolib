use super::decode_record::decode_record;
use super::encode_record::encode_record;
use super::io_store_error::io_store_error;
use super::record_file_name::record_file_name;
use super::{FileStore, Store, StoreError, StoreErrorKind};
use crate::lifecycle::WorkOrder;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

impl Store for FileStore {
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        let mut names = fs::read_dir(&self.folder)
            .and_then(|entries| {
                entries
                    .map(|entry| entry.map(|entry| entry.file_name()))
                    .collect::<io::Result<Vec<_>>>()
            })
            .map_err(|error| io_store_error(&error, false))?;
        names.retain(|name| name.as_encoded_bytes().ends_with(b".json"));
        names.sort();

        let mut orders = Vec::new();
        for name in names {
            match fs::read(self.folder.join(name)) {
                Ok(bytes) => orders.extend(decode_record(&bytes).ok()),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(io_store_error(&error, false)),
            }
        }
        Ok(orders)
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        let Ok(name) = record_file_name(id) else {
            return Ok(None);
        };
        match fs::read(self.folder.join(name)) {
            Ok(bytes) => Ok(Some(decode_record(&bytes)?).filter(|order| order.id == id)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io_store_error(&error, false)),
        }
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        let name = record_file_name(&order.id)?;
        refuse_foreign_record(&self.folder, &name, &order.id)?;
        let number = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = self
            .folder
            .join(format!("{name}.{}.{number}.tmp", process::id()));
        replace_record(&self.folder, &temp, &name, &encode_record(order)).map_err(|error| {
            let _ = fs::remove_file(&temp);
            io_store_error(&error, true)
        })
    }

    fn hold<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, StoreError> {
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.folder.join(".lock"))
            .and_then(|file| file.lock().map(|()| file))
            .map_err(|error| io_store_error(&error, false))?;
        let result = work(self);
        let _ = lock.unlock();
        Ok(result)
    }
}

fn refuse_foreign_record(folder: &Path, name: &str, id: &str) -> Result<(), StoreError> {
    let saved = fs::read(folder.join(name))
        .ok()
        .and_then(|bytes| decode_record(&bytes).ok());
    match saved {
        Some(other) if other.id != id => Err(StoreError {
            kind: StoreErrorKind::Access,
            reason: format!("foreign-record: {name} holds {}, not {id}", other.id),
        }),
        _ => Ok(()),
    }
}

fn replace_record(folder: &Path, temp: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(temp, folder.join(name))?;
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}
