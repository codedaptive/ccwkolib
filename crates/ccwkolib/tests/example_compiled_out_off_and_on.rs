#[path = "../examples/dark_modes/without_ledger.rs"]
mod without_ledger;
#[path = "../examples/dark_modes/with_ledger.rs"]
mod with_ledger;

use ccwkolib::{Mode, Settings};

#[test]
fn example_compiled_out_off_and_on() {
    let paths = vec!["src".into(), "docs/".into()];
    assert_eq!(without_ledger::run(&paths), vec!["checked src", "checked docs/"]);
    assert_eq!(with_ledger::run(&paths, &Settings::default()), vec!["checked src", "checked docs/"]);
    assert_eq!(with_ledger::run(&paths, &Settings { mode: Mode::On, store: Some("memory".into()) }),
        vec!["checked src", "checked docs/", "work order example-1 cut"]);
}
