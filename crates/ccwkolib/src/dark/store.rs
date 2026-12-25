use super::StoreError;
use crate::lifecycle::WorkOrder;

pub trait Store {
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError>;
    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError>;
    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError>;
}
