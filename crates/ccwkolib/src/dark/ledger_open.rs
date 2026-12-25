use super::{Ledger, Mode, Settings};
use crate::lifecycle::Refusal;

pub fn ledger_open<S>(
    settings: &Settings,
    connect: impl FnOnce(&str) -> S,
) -> Result<Ledger<S>, Refusal> {
    if settings.mode == Mode::Off {
        return Ok(Ledger::Disabled);
    }
    match settings.store.as_deref() {
        Some(name) if !name.trim().is_empty() => Ok(Ledger::Enabled(connect(name))),
        _ => Err(Refusal {
            rule: "store-not-named".to_string(),
            reason: "the ledger is on but its settings name no store".to_string(),
        }),
    }
}
