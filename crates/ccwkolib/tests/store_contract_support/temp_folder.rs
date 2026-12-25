use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub fn temp_folder() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "ccwkolib-store-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
