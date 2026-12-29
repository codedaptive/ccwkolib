#[path = "store_contract_support/order.rs"]
mod order;
#[path = "store_contract_support/temp_folder.rs"]
mod temp_folder;

use std::fs::{self, OpenOptions, TryLockError};
use std::path::Path;

use ccwkolib::{ledger_cut, Answer, CutRequest, FileStore, LandingSet, Ledger, Report, Store, StoreErrorKind};
use order::order;
use temp_folder::temp_folder;

#[test]
fn open_creates_nothing() {
    let folder = temp_folder();
    fs::write(&folder, b"not a folder").unwrap();
    let error = FileStore::open(&folder).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.contains(folder.to_str().unwrap()), "{}", error.reason);
    fs::remove_file(&folder).unwrap();

    fs::create_dir(&folder).unwrap();
    let mut store = FileStore::open(&folder).unwrap();
    assert_eq!(store.read_all().unwrap(), vec![]);
    let error = store.hold(|_| ()).unwrap_err();
    assert_eq!(error.kind, StoreErrorKind::Access);
    assert!(error.reason.contains(folder.to_str().unwrap()), "{}", error.reason);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn missing_store_fails_every_use_until_it_is_created() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    let set = LandingSet { name: "pair".into(), members: vec![], named_at: "2026-01-01T00:00:00Z".into(), squashed: Default::default(), ended_at: None };
    for (label, error) in [
        ("read_all", store.read_all().unwrap_err()),
        ("read", store.read("wo-1").unwrap_err()),
        ("read_sets", store.read_sets().unwrap_err()),
        ("read_set", store.read_set("pair").unwrap_err()),
        ("write", store.write(&order("wo-1")).unwrap_err()),
        ("write_set", store.write_set(&set).unwrap_err()),
        ("hold", store.hold(|_| ()).unwrap_err()),
    ] {
        assert_eq!(error.kind, StoreErrorKind::Access, "{label}");
        assert_eq!(error.reason, format!("store {} does not exist", folder.display()), "{label}");
        assert!(!folder.exists(), "{label}");
    }

    store.create_if_missing().unwrap();
    assert!(folder.join(".lock").is_file());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    store.hold(|_| ()).unwrap();
    fs::remove_dir_all(folder).unwrap();
}

fn entries(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder).unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn cut_into_folder_without_lock_makes_lock() {
    let request = |attempt_of: Option<&str>| CutRequest {
        id: "new".into(), group: "lib".into(), parent: None, dependencies: vec![], attempt_of: attempt_of.map(String::from),
        goal: Some("goal".into()), done_when: Some("done".into()), declared_paths: vec![],
        partners: None, folder: None,
    };
    let report = || Report { at: "2026-12-25T00:00:00Z".into(), actor: "tester".into(), evidence: vec![] };
    for (label, held, before, after) in [
        ("empty folder", None, vec![], vec![".lock", "new.json"]),
        ("record without lock", Some("held"), vec!["held.json"], vec![".lock", "held.json", "new.json"]),
    ] {
        let folder = temp_folder();
        fs::create_dir(&folder).unwrap();
        let mut store = FileStore::open(&folder).unwrap();
        if let Some(id) = held { store.write(&order(id)).unwrap(); }
        assert_eq!(entries(&folder), before, "{label}");
        let mut ledger = Ledger::Enabled(store);

        let refused = ledger_cut(&mut ledger, request(Some("ghost")), report());
        assert!(matches!(&refused, Answer::Refused(r) if r.rule == "attempt-unknown"), "{label}: {refused:?}");
        assert_eq!(entries(&folder), before, "{label}");

        let done = ledger_cut(&mut ledger, request(None), report());
        assert!(matches!(&done, Answer::Done(order) if order.id == "new"), "{label}: {done:?}");
        assert_eq!(entries(&folder), after, "{label}");
        fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
fn record_file_is_named_from_the_id() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    store.create_if_missing().unwrap();
    let record = order("wo-1");
    store.write(&record).unwrap();
    assert!(folder.join(".lock").is_file());
    assert!(folder.join("wo-1.json").is_file());
    assert_eq!(store.read("wo-1").unwrap(), Some(record));
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn set_file_is_named_from_the_name_in_sets_folder() {
    let folder = temp_folder();
    let mut store = FileStore::open(&folder).unwrap();
    store.create_if_missing().unwrap();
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
    store.create_if_missing().unwrap();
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
    store.create_if_missing().unwrap();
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
