#[path = "store_contract_support/order.rs"]
mod order;
#[path = "store_contract_support/temp_folder.rs"]
mod temp_folder;

use std::fs::{self, OpenOptions, TryLockError};

use ccwkolib::{FileStore, LandingSet, Store, StoreErrorKind};
use order::order;
use temp_folder::temp_folder;

#[test]
fn record_file_is_named_from_the_id() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    let record = order("wo-1");
    store.write(&record).unwrap();
    assert!(folder.join("wo-1.json").is_file());
    assert_eq!(store.read("wo-1").unwrap(), Some(record));
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn set_file_is_named_from_the_name_in_sets_folder() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    assert!(!folder.join("sets").exists());
    let mut set = LandingSet { name: "pair".into(), members: vec![], named_at: "2026-01-01T00:00:00Z".into(), squashed: Default::default(), ended_at: None };
    store.write_set(&set).unwrap();
    assert!(folder.join("sets/pair.json").is_file());
    set.name = "a/b".into();
    let error = store.write_set(&set).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.starts_with("bad-id"));
    assert!(!folder.join("sets/a/b.json").exists());
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn leftover_temp_file_is_ignored() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    let record = order("w");
    store.write(&record).unwrap();
    fs::write(folder.join("w.json.999.0.tmp"), b"{").unwrap();
    assert_eq!(store.read_all().unwrap(), vec![record.clone()]);
    assert_eq!(store.read("w").unwrap(), Some(record));
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn hold_excludes_a_second_holder() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    store.hold(|_| {
        let other = OpenOptions::new().read(true).write(true).open(folder.join(".lock")).unwrap();
        assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
    }).unwrap();
    let other = OpenOptions::new().read(true).write(true).open(folder.join(".lock")).unwrap();
    assert!(other.try_lock().is_ok());
    drop(other);
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}
