use super::history_value::history_value;
use super::record_value::record_value;
use crate::lifecycle::OpenOrder;
use serde_json::{json, Value};

pub fn open_order_value(open: &OpenOrder) -> Value {
    let last = &open.last_outcomes;
    json!({
        "record": record_value(&open.order),
        "last_outcomes": {
            "join": last.join.as_ref().map(history_value),
            "zone_test": last.zone_test.as_ref().map(history_value),
            "push": last.push.as_ref().map(history_value),
            "failed_landing": last.failed_landing.as_ref().map(history_value),
        },
        "gaps": open.gaps,
    })
}
