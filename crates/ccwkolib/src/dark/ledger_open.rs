use super::{Answer, Ledger, Mode, Settings, StoreError};
use crate::lifecycle::Refusal;

pub fn ledger_open<S>(
    settings: &Settings,
    connect: impl FnOnce(&str) -> Result<S, StoreError>,
) -> Answer<Ledger<S>> {
    if settings.mode == Mode::Off {
        return Answer::Done(Ledger::Disabled);
    }
    match settings.store.as_deref() {
        Some(name) if !name.trim().is_empty() => match connect(name) {
            Ok(store) => Answer::Done(Ledger::Enabled(store)),
            Err(error) => Answer::StoreFailed(error),
        },
        _ => Answer::Refused(Refusal {
            rule: "store-not-named".to_string(),
            reason: "the ledger is on but its settings name no store".to_string(),
        }),
    }
}
