#[path = "store_contract_support/order.rs"]
mod order;
#[path = "store_contract_support/temp_folder.rs"]
mod temp_folder;

use std::fs::{self, OpenOptions, TryLockError};

use ccwkolib::{FileStore, Store, StoreErrorKind};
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
fn bad_id_is_refused() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    for id in ["a/b", "a\\b", "..", "a..b", "a\0b", "a\nb", "a\rb", ""] {
        assert_eq!(store.read(id).unwrap(), None, "id {id:?}");
        let error = store.write(&order(id)).unwrap_err();
        assert_eq!(error.kind, StoreErrorKind::Access, "id {id:?}");
        assert!(error.reason.starts_with("bad-id"), "id {id:?}: {}", error.reason);
        let entries: Vec<_> = fs::read_dir(&folder).unwrap()
            .map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, vec![std::ffi::OsString::from(".lock")], "id {id:?}");
    }
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn clashing_id_is_refused() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    store.write(&order("wo-1")).unwrap();
    fs::copy(folder.join("wo-1.json"), folder.join("wo-2.json")).unwrap();
    let before = fs::read(folder.join("wo-2.json")).unwrap();
    assert_eq!(store.read("wo-2").unwrap(), None);
    let error = store.write(&order("wo-2")).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.starts_with("id-clash"));
    assert_eq!(fs::read(folder.join("wo-2.json")).unwrap(), before);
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
