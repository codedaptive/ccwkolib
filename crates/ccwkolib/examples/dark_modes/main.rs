mod with_ledger;
mod without_ledger;

use ccwkolib::{Mode, Settings};

fn main() {
    let paths = ["src".to_string(), "docs/".to_string()];
    let on = Settings {
        mode: Mode::On,
        store: Some("memory".to_string()),
    };
    for (name, lines) in [
        ("compiled out", without_ledger::run(&paths)),
        ("off", with_ledger::run(&paths, &Settings::default())),
        ("on", with_ledger::run(&paths, &on)),
    ] {
        println!("{name}");
        for line in lines {
            println!("  {line}");
        }
    }
}
