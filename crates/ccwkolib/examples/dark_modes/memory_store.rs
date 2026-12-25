use ccwkolib::{Store, StoreError, WorkOrder};
use std::cell::Cell;

#[derive(Default)]
pub struct MemoryStore {
    pub records: Vec<WorkOrder>,
    pub reads: Cell<usize>,
    pub writes: usize,
}

impl Store for MemoryStore {
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError> {
        self.reads.set(self.reads.get() + 1);
        Ok(self.records.clone())
    }

    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError> {
        self.reads.set(self.reads.get() + 1);
        Ok(self.records.iter().find(|order| order.id == id).cloned())
    }

    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError> {
        self.writes += 1;
        if let Some(existing) = self.records.iter_mut().find(|existing| existing.id == order.id) {
            *existing = order.clone();
        } else {
            self.records.push(order.clone());
        }
        Ok(())
    }
}
