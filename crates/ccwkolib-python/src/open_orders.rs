use crate::answer_value::answer_value;
use crate::json_to_py::json_to_py;
use crate::open_store::open_store;
use ccwkolib_core::{ledger_list, open_order_value};
use pyo3::prelude::*;
use serde_json::Value;

#[pyfunction(signature = (store))]
pub(crate) fn open_orders(py: Python<'_>, store: String) -> PyResult<Py<PyAny>> {
    let orders = answer_value(py, ledger_list(&open_store(py, store)?), None)?;
    json_to_py(py, Value::Array(orders.iter().map(open_order_value).collect()))
}
