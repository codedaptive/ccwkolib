use super::StoreError;
use crate::lifecycle::Refusal;

#[derive(Debug, PartialEq)]
pub enum Answer<T> {
    Disabled,
    Done(T),
    Refused(Refusal),
    NotFound,
    StoreFailed(StoreError),
}
