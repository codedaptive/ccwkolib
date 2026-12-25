use ccwkolib::{Ledger, MemoryRecord, MemoryStore, StoreError, StoreErrorKind};

use super::StoreUnderTest;

pub struct MemoryHarness {
    ledger: Ledger<MemoryStore>,
}

impl StoreUnderTest for MemoryHarness {
    type Store = MemoryStore;

    fn new() -> Self {
        Self { ledger: Ledger::Enabled(MemoryStore::default()) }
    }

    fn missing() -> Self { Self::new() }

    fn initially_exists() -> bool { true }

    fn ledger(&mut self) -> &mut Ledger<Self::Store> {
        &mut self.ledger
    }

    fn plant_bytes(&mut self, id: &str, bytes: &[u8]) {
        self.store().records.insert(id.into(), MemoryRecord::Bytes(bytes.to_vec()));
    }

    fn plant_torn(&mut self, id: &str) {
        self.store().records.insert(id.into(), MemoryRecord::Bytes(b"{".to_vec()));
    }

    fn plant_torn_set(&mut self, name: &str) {
        self.store().sets.insert(name.into(), MemoryRecord::Bytes(b"{".to_vec()));
    }

    fn plant_set_bytes(&mut self, name: &str, bytes: &[u8]) {
        self.store().sets.insert(name.into(), MemoryRecord::Bytes(bytes.to_vec()));
    }

    fn set_bytes(&self, name: &str) -> Option<Vec<u8>> {
        let Ledger::Enabled(store) = &self.ledger else { panic!("test store is disabled") };
        match store.sets.get(name) {
            Some(MemoryRecord::Bytes(bytes)) => Some(bytes.clone()),
            _ => None,
        }
    }

    fn plant_unreadable(&mut self, id: &str) {
        self.store().records.insert(id.into(), MemoryRecord::Unreadable(StoreError {
            kind: StoreErrorKind::Access,
            reason: "unreadable".into(),
        }));
    }

    fn break_writes(&mut self) {
        self.store().write_fault = Some(StoreError {
            kind: StoreErrorKind::Io,
            reason: "write failed".into(),
        });
    }

    fn bytes(&self, id: &str) -> Option<Vec<u8>> {
        let Ledger::Enabled(store) = &self.ledger else { panic!("test store is disabled") };
        match store.records.get(id) {
            Some(MemoryRecord::Bytes(bytes)) => Some(bytes.clone()),
            _ => None,
        }
    }
}
