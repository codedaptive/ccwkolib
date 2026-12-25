use super::decode_record::decode_record;
use super::encode_record::encode_record;
use super::record_file_name::record_file_name;
use super::{MemoryRecord, Store, StoreError, StoreErrorKind};
use crate::lifecycle::WorkOrder;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    pub records: BTreeMap<String, MemoryRecord>,
    pub write_fault: Option<StoreError>,
    pub writes: usize,
}

impl Store for MemoryStore {
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        let mut orders = Vec::new();
        for record in self.records.values() {
            match record {
                MemoryRecord::Bytes(bytes) => orders.extend(decode_record(bytes).ok()),
                MemoryRecord::Unreadable(error) => return Err(error.clone()),
            }
        }
        Ok(orders)
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        if record_file_name(id).is_err() {
            return Ok(None);
        }
        match self.records.get(id) {
            None => Ok(None),
            Some(MemoryRecord::Bytes(bytes)) => {
                Ok(Some(decode_record(bytes)?).filter(|order| order.id == id))
            }
            Some(MemoryRecord::Unreadable(error)) => Err(error.clone()),
        }
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        record_file_name(&order.id)?;
        if let Some(error) = &self.write_fault {
            return Err(error.clone());
        }
        match self.records.get(&order.id) {
            Some(MemoryRecord::Unreadable(error)) => return Err(error.clone()),
            Some(MemoryRecord::Bytes(bytes)) => refuse_foreign_record(bytes, &order.id)?,
            None => {}
        }
        self.records
            .insert(order.id.clone(), MemoryRecord::Bytes(encode_record(order)));
        self.writes += 1;
        Ok(())
    }

    fn hold<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, StoreError> {
        Ok(work(self))
    }
}

fn refuse_foreign_record(bytes: &[u8], id: &str) -> Result<(), StoreError> {
    match decode_record(bytes) {
        Ok(other) if other.id != id => Err(StoreError {
            kind: StoreErrorKind::Access,
            reason: format!("foreign-record: {id} holds {}, not {id}", other.id),
        }),
        _ => Ok(()),
    }
}
