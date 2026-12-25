use super::decode_record::decode_record;
use super::encode_record::encode_record;
use super::{MemoryRecord, Store, StoreError};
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
        match self.records.get(id) {
            None => Ok(None),
            Some(MemoryRecord::Bytes(bytes)) => decode_record(bytes).map(Some),
            Some(MemoryRecord::Unreadable(error)) => Err(error.clone()),
        }
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        if let Some(error) = &self.write_fault {
            return Err(error.clone());
        }
        if let Some(MemoryRecord::Unreadable(error)) = self.records.get(&order.id) {
            return Err(error.clone());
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
