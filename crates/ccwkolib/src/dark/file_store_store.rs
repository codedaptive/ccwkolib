use super::decode_record::decode_record;
use super::decode_set::decode_set;
use super::encode_record::encode_record;
use super::encode_set::encode_set;
use super::file_store::Creation;
use super::io_store_error::io_store_error;
use super::read_record::read_record;
use super::read_records::read_records;
use super::record_file_name::record_file_name;
use super::write_record::write_record;
use super::{FileStore, Store, StoreError, StoreErrorKind};
use crate::lifecycle::WorkOrder;
use crate::sets::LandingSet;
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;

const SETS: &str = "sets";

impl Store for FileStore {
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        if self.creation == Creation::IfMissing
            && !self
                .folder
                .try_exists()
                .map_err(|error| io_store_error(&error, false))?
        {
            return Ok(Vec::new());
        }
        read_records(&self.folder, decode_record)
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        Ok(read_record(&self.folder, id, decode_record)?.filter(|order| order.id == id))
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        if self.creation == Creation::IfMissing {
            ensure_store(&self.folder)?;
        }
        let saved = read_record(&self.folder, &order.id, decode_record);
        write_record(
            &self.folder,
            &order.id,
            saved.ok().flatten().map(|saved| saved.id),
            &encode_record(order),
        )
    }

    fn read_sets(&self) -> Result<Vec<LandingSet>, StoreError> {
        let folder = self.folder.join(SETS);
        if !folder
            .try_exists()
            .map_err(|error| io_store_error(&error, false))?
        {
            return Ok(Vec::new());
        }
        let mut sets = read_records(&folder, decode_set)?;
        sets.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(sets)
    }

    fn read_set(&self, name: &str) -> Result<Option<LandingSet>, StoreError> {
        Ok(read_record(&self.folder.join(SETS), name, decode_set)?.filter(|set| set.name == name))
    }

    fn write_set(&mut self, set: &LandingSet) -> Result<(), StoreError> {
        record_file_name(&set.name)?;
        if self.creation == Creation::IfMissing {
            ensure_store(&self.folder)?;
        }
        let folder = self.folder.join(SETS);
        fs::create_dir_all(&folder).map_err(|error| io_store_error(&error, true))?;
        let saved = read_record(&folder, &set.name, decode_set);
        write_record(
            &folder,
            &set.name,
            saved.ok().flatten().map(|saved| saved.name),
            &encode_set(set),
        )
    }

    fn hold<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, StoreError> {
        let lock = match self.creation {
            Creation::IfMissing => ensure_store(&self.folder)?,
            Creation::ExistingOnly => OpenOptions::new()
                .read(true)
                .write(true)
                .open(self.folder.join(".lock"))
                .map_err(|error| match error.kind() {
                    ErrorKind::NotFound => StoreError {
                        kind: StoreErrorKind::Access,
                        reason: format!(
                            "store {} is not a store: it has no .lock",
                            self.folder.display()
                        ),
                    },
                    _ => io_store_error(&error, false),
                })?,
        };
        lock.lock().map_err(|error| io_store_error(&error, false))?;
        let result = work(self);
        let _ = lock.unlock();
        Ok(result)
    }
}

fn ensure_store(folder: &Path) -> Result<File, StoreError> {
    fs::create_dir_all(folder)
        .and_then(|()| {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .open(folder.join(".lock"))
        })
        .map_err(|error| io_store_error(&error, true))
}
