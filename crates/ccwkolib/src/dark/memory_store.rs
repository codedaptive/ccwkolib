use super::decode_record::decode_record;
use super::decode_set::decode_set;
use super::encode_record::encode_record;
use super::encode_set::encode_set;
use super::record_file_name::record_file_name;
use super::refuse_foreign_record::refuse_foreign_record;
use super::{MemoryRecord, Store, StoreError};
use crate::lifecycle::WorkOrder;
use crate::sets::LandingSet;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    pub records: BTreeMap<String, MemoryRecord>,
    pub sets: BTreeMap<String, MemoryRecord>,
    pub write_fault: Option<StoreError>,
    pub writes: usize,
}

impl Store for MemoryStore {
    fn exists(&self) -> Result<bool, StoreError> {
        Ok(true)
    }

    fn create_if_missing(&mut self) -> Result<(), StoreError> {
        Ok(())
    }

    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        decode_all(&self.records, decode_record, false)
    }

    fn read_all_strict(&self) -> Result<Vec<WorkOrder>, StoreError> {
        decode_all(&self.records, decode_record, true)
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        Ok(decode_one(&self.records, id, decode_record)?.filter(|order| order.id == id))
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        let saved = decode_one(&self.records, &order.id, decode_record);
        replace(
            &mut self.records,
            &self.write_fault,
            &order.id,
            saved.ok().flatten().map(|saved| saved.id),
            encode_record(order),
        )?;
        self.writes += 1;
        Ok(())
    }

    fn read_sets(&self) -> Result<Vec<LandingSet>, StoreError> {
        decode_all(&self.sets, decode_set, false)
    }

    fn read_set(&self, name: &str) -> Result<Option<LandingSet>, StoreError> {
        Ok(decode_one(&self.sets, name, decode_set)?.filter(|set| set.name == name))
    }

    fn write_set(&mut self, set: &LandingSet) -> Result<(), StoreError> {
        record_file_name(&set.name)?;
        let saved = decode_one(&self.sets, &set.name, decode_set);
        replace(
            &mut self.sets,
            &self.write_fault,
            &set.name,
            saved.ok().flatten().map(|saved| saved.name),
            encode_set(set),
        )?;
        self.writes += 1;
        Ok(())
    }

    fn hold<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, StoreError> {
        Ok(work(self))
    }
}

fn decode_all<T>(
    records: &BTreeMap<String, MemoryRecord>,
    decode: fn(&[u8]) -> Result<T, StoreError>,
    strict: bool,
) -> Result<Vec<T>, StoreError> {
    let mut decoded = Vec::new();
    for record in records.values() {
        match record {
            MemoryRecord::Bytes(bytes) if strict => decoded.push(decode(bytes)?),
            MemoryRecord::Bytes(bytes) => decoded.extend(decode(bytes).ok()),
            MemoryRecord::Unreadable(error) => return Err(error.clone()),
        }
    }
    Ok(decoded)
}

fn decode_one<T>(
    records: &BTreeMap<String, MemoryRecord>,
    id: &str,
    decode: fn(&[u8]) -> Result<T, StoreError>,
) -> Result<Option<T>, StoreError> {
    if record_file_name(id).is_err() {
        return Ok(None);
    }
    match records.get(id) {
        None => Ok(None),
        Some(MemoryRecord::Bytes(bytes)) => decode(bytes).map(Some),
        Some(MemoryRecord::Unreadable(error)) => Err(error.clone()),
    }
}

fn replace(
    records: &mut BTreeMap<String, MemoryRecord>,
    write_fault: &Option<StoreError>,
    id: &str,
    saved_id: Option<String>,
    bytes: Vec<u8>,
) -> Result<(), StoreError> {
    record_file_name(id)?;
    if let Some(error) = write_fault {
        return Err(error.clone());
    }
    if let Some(MemoryRecord::Unreadable(error)) = records.get(id) {
        return Err(error.clone());
    }
    refuse_foreign_record(id, saved_id)?;
    records.insert(id.to_string(), MemoryRecord::Bytes(bytes));
    Ok(())
}
