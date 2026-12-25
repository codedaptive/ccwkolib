use super::{ledger_open, Answer, Ledger, Mode, Settings, StoreError, StoreErrorKind};

#[test]
fn disabled_needs_no_configuration() {
    assert_eq!(
        ledger_open::<String>(&Settings::default(), |_| panic!("connect called")),
        Answer::Done(Ledger::Disabled)
    );
}

#[test]
fn enabled_requires_explicit_store() {
    for store in [None, Some("  ".to_string())] {
        let settings = Settings { mode: Mode::On, store };
        let answer = ledger_open::<String>(&settings, |_| panic!("connect called"));
        let Answer::Refused(refusal) = answer else {
            panic!("expected a refusal, got {answer:?}")
        };
        assert_eq!(refusal.rule, "store-not-named");
    }
    let settings = Settings { mode: Mode::On, store: Some("memory".into()) };
    let fault = StoreError { kind: StoreErrorKind::Io, reason: "disk gone".into() };
    for (label, connected, expected) in [
        ("connected", Ok("open"), Answer::Done(Ledger::Enabled("open"))),
        ("store fault", Err(fault.clone()), Answer::StoreFailed(fault)),
    ] {
        let answer = ledger_open(&settings, |name| {
            assert_eq!(name, "memory", "{label}");
            connected
        });
        assert_eq!(answer, expected, "{label}");
    }
}
