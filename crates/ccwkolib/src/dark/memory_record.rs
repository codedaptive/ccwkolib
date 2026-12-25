use super::StoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryRecord {
    Bytes(Vec<u8>),
    Unreadable(StoreError),
}
