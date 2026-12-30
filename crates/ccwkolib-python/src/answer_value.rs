use ccwkolib_core::{Answer, StoreErrorKind};
use pyo3::prelude::*;

use crate::not_found_error::NotFoundError;
use crate::rule_error::RuleError;
use crate::store_error::StoreError;

pub(crate) fn answer_value<T>(
    py: Python<'_>,
    answer: Answer<T>,
    order: Option<&str>,
) -> PyResult<T> {
    let (raise, reason, detail): (fn(String) -> PyErr, String, Option<(&str, String)>) =
        match answer {
            Answer::Done(done) => return Ok(done),
            Answer::Refused(refusal) => (
                RuleError::new_err::<String>,
                refusal.reason,
                Some(("rule", refusal.rule)),
            ),
            Answer::Disabled => (
                RuleError::new_err::<String>,
                "the ledger is off: no store is named".to_owned(),
                Some(("rule", "store-not-named".to_owned())),
            ),
            Answer::NotFound => (
                NotFoundError::new_err::<String>,
                format!(
                    "no {} in the store",
                    order.map_or_else(String::new, |id| format!("work order {id}"))
                ),
                None,
            ),
            Answer::StoreFailed(fault) => {
                let kind = match fault.kind {
                    StoreErrorKind::Torn => "torn",
                    StoreErrorKind::Access => "access",
                    StoreErrorKind::Io => "io",
                };
                (
                    StoreError::new_err::<String>,
                    fault.reason,
                    Some(("kind", kind.to_owned())),
                )
            }
        };
    let error = raise(reason.clone());
    let value = error.value(py);
    value.setattr("reason", reason)?;
    if let Some((name, text)) = detail {
        value.setattr(name, text)?;
    }
    Err(error)
}
