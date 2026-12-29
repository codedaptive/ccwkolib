use super::decode_record::decode_record;
use super::decode_set::decode_set;
use super::encode_record::encode_record;
use super::encode_set::encode_set;
use super::io_store_error::io_store_error;
use super::read_record::read_record;
use super::read_records::read_records;
use super::record_file_name::record_file_name;
use super::store_present::store_present;
use super::write_record::write_record;
use super::{FileStore, Store, StoreError, StoreErrorKind};
use crate::lifecycle::WorkOrder;
use crate::sets::LandingSet;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;

const LOCK: &str = ".lock";
const SETS: &str = "sets";

impl Store for FileStore {
    fn exists(&self) -> Result<bool, StoreError> {
        store_present(&self.folder)
    }

    fn create_if_missing(&mut self) -> Result<(), StoreError> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| {
                OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(false)
                    .open(self.folder.join(LOCK))
            })
            .map(drop)
            .map_err(|error| io_store_error(&error, true))
    }

    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        require_store(&self.folder)?;
        read_records(&self.folder, decode_record, false)
    }

    fn read_all_strict(&self) -> Result<Vec<WorkOrder>, StoreError> {
        require_store(&self.folder)?;
        read_records(&self.folder, decode_record, true)
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        require_store(&self.folder)?;
        Ok(read_record(&self.folder, id, decode_record)?.filter(|order| order.id == id))
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        require_store(&self.folder)?;
        let saved = read_record(&self.folder, &order.id, decode_record);
        write_record(
            &self.folder,
            &order.id,
            saved.ok().flatten().map(|saved| saved.id),
            &encode_record(order),
        )
    }

    fn read_sets(&self) -> Result<Vec<LandingSet>, StoreError> {
        require_store(&self.folder)?;
        let folder = self.folder.join(SETS);
        if !folder
            .try_exists()
            .map_err(|error| io_store_error(&error, false))?
        {
            return Ok(Vec::new());
        }
        let mut sets = read_records(&folder, decode_set, false)?;
        sets.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(sets)
    }

    fn read_set(&self, name: &str) -> Result<Option<LandingSet>, StoreError> {
        require_store(&self.folder)?;
        Ok(read_record(&self.folder.join(SETS), name, decode_set)?.filter(|set| set.name == name))
    }

    fn write_set(&mut self, set: &LandingSet) -> Result<(), StoreError> {
        require_store(&self.folder)?;
        record_file_name(&set.name)?;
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
        require_store(&self.folder)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.folder.join(LOCK))
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => StoreError {
                    kind: StoreErrorKind::Access,
                    reason: format!(
                        "store {} is not a store: it has no .lock",
                        self.folder.display()
                    ),
                },
                _ => io_store_error(&error, false),
            })?;
        lock.lock().map_err(|error| io_store_error(&error, false))?;
        let result = work(self);
        let _ = lock.unlock();
        Ok(result)
    }
}

fn require_store(folder: &Path) -> Result<(), StoreError> {
    if store_present(folder)? {
        return Ok(());
    }
    Err(StoreError {
        kind: StoreErrorKind::Access,
        reason: format!("store {} does not exist", folder.display()),
    })
}
