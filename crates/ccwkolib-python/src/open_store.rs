use ccwkolib_core::{ledger_open, FileStore, Ledger, Mode, Settings};
use pyo3::prelude::*;

use crate::answer_value::answer_value;

pub(crate) fn open_store(py: Python<'_>, store: String) -> PyResult<Ledger<FileStore>> {
    let settings = Settings {
        mode: Mode::On,
        store: Some(store),
    };
    answer_value(
        py,
        ledger_open(&settings, |folder| FileStore::open(folder)),
        None,
    )
}
