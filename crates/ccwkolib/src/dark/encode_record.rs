use super::record_value::record_value;
use crate::lifecycle::WorkOrder;

pub(crate) fn encode_record(order: &WorkOrder) -> Vec<u8> {
    format!("{:#}\n", record_value(order)).into_bytes()
}
