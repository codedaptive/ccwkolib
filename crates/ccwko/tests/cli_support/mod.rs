use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub fn temp_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "ccwko-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[allow(dead_code)]
pub fn run(args: &[&str]) -> (i32, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_ccwko"))
        .args(args)
        .output()
        .unwrap();
    let parsed = serde_json::from_slice(&output.stdout);
    assert!(parsed.is_ok(), "stdout is not JSON: {:?}", output.stdout);
    (output.status.code().unwrap(), parsed.unwrap())
}

#[allow(dead_code)]
pub fn action(store: &Path, command: &str, id: &str, flags: &[&str]) -> (i32, Value) {
    let mut args = vec![command, id, "--store", store.to_str().unwrap(), "--json",
        "--at", "2026-12-25T10:00:00Z", "--actor", "frey"];
    args.extend_from_slice(flags);
    run(&args)
}

#[allow(dead_code)]
pub fn cut(store: &Path, id: &str) -> (i32, Value) {
    run(&[
        "cut", id, "--store", store.to_str().unwrap(), "--json", "--group", "lib",
        "--goal", "deliver", "--done-when", "verified", "--at", "2026-12-25T10:00:00Z",
        "--actor", "frey",
    ])
}
