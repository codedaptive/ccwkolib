use super::{StoppedBatch, StoreError};
use crate::lifecycle::WorkOrder;
use crate::sets::LandingSet;

pub trait Store {
    fn exists(&self) -> Result<bool, StoreError>;
    fn create_if_missing(&mut self) -> Result<(), StoreError>;
    fn read_all(&self) -> Result<Vec<WorkOrder>, StoreError>;
    fn read_all_strict(&self) -> Result<Vec<WorkOrder>, StoreError>;
    fn read(&self, id: &str) -> Result<Option<WorkOrder>, StoreError>;
    fn write(&mut self, order: &WorkOrder) -> Result<(), StoreError>;
    fn read_sets(&self) -> Result<Vec<LandingSet>, StoreError>;
    fn read_set(&self, name: &str) -> Result<Option<LandingSet>, StoreError>;
    fn write_set(&mut self, set: &LandingSet) -> Result<(), StoreError>;
    fn hold<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, StoreError>
    where
        Self: Sized;

    fn write_batch(&mut self, orders: &[WorkOrder]) -> Result<(), StoppedBatch> {
        for (index, order) in orders.iter().enumerate() {
            self.write(order).map_err(|error| StoppedBatch {
                completed: orders[..index].to_vec(),
                error,
            })?;
        }
        Ok(())
    }
}
