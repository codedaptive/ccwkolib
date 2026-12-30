mod answer_value;
mod cleanup_pending;
mod cleanup_resolved;
mod close;
mod evaluate;
mod json_to_py;
mod not_found_error;
mod open_orders;
mod open_store;
mod record_result;
mod rule_error;
mod store_error;
mod string_sequence;
mod usage;
mod usage_error;

use pyo3::prelude::*;

#[pymodule]
fn ccwkolib(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("UsageError", py.get_type::<usage_error::UsageError>())?;
    module.add("RuleError", py.get_type::<rule_error::RuleError>())?;
    module.add(
        "NotFoundError",
        py.get_type::<not_found_error::NotFoundError>(),
    )?;
    module.add("StoreError", py.get_type::<store_error::StoreError>())?;
    module.add_function(wrap_pyfunction!(open_orders::open_orders, module)?)?;
    module.add_function(wrap_pyfunction!(record_result::record_result, module)?)?;
    module.add_function(wrap_pyfunction!(evaluate::evaluate, module)?)?;
    module.add_function(wrap_pyfunction!(close::close, module)?)?;
    module.add_function(wrap_pyfunction!(cleanup_pending::cleanup_pending, module)?)?;
    module.add_function(wrap_pyfunction!(cleanup_resolved::cleanup_resolved, module)?)
}
