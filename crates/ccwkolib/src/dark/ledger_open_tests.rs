use super::{ledger_open, Ledger, Mode, Settings};

#[test]
fn disabled_needs_no_configuration() {
    assert_eq!(ledger_open::<String>(&Settings::default(), |_| panic!("connect called")), Ok(Ledger::Disabled));
}

#[test]
fn enabled_requires_explicit_store() {
    for store in [None, Some("  ".to_string())] {
        let settings = Settings { mode: Mode::On, store };
        assert_eq!(ledger_open(&settings, str::to_string).unwrap_err().rule, "store-not-named");
    }
    let settings = Settings { mode: Mode::On, store: Some("memory".into()) };
    assert_eq!(ledger_open(&settings, str::to_string), Ok(Ledger::Enabled("memory".into())));
}
