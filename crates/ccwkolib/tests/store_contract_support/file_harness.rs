use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use ccwkolib::{FileStore, Ledger, Store};

use super::{temp_folder, StoreUnderTest};

pub struct FileHarness {
    ledger: Ledger<FileStore>,
    folder: PathBuf,
}

impl StoreUnderTest for FileHarness {
    type Store = FileStore;

    fn new() -> Self {
        let folder = temp_folder();
        fs::create_dir(&folder).unwrap();
        let mut store = FileStore::open(&folder).unwrap();
        store.create_if_missing().unwrap();
        Self { ledger: Ledger::Enabled(store), folder }
    }

    fn missing() -> Self {
        let folder = temp_folder();
        let store = FileStore::open(&folder).unwrap();
        Self { ledger: Ledger::Enabled(store), folder }
    }

    fn initially_exists() -> bool { false }

    fn ledger(&mut self) -> &mut Ledger<Self::Store> {
        &mut self.ledger
    }

    fn plant_bytes(&mut self, id: &str, bytes: &[u8]) {
        let path = self.folder.join(format!("{id}.json"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn plant_torn(&mut self, id: &str) {
        fs::write(self.folder.join(format!("{id}.json")), b"{").unwrap();
    }

    fn plant_torn_set(&mut self, name: &str) {
        let folder = self.folder.join("sets");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{name}.json")), b"{").unwrap();
    }

    fn plant_set_bytes(&mut self, name: &str, bytes: &[u8]) {
        let folder = self.folder.join("sets");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{name}.json")), bytes).unwrap();
    }

    fn set_bytes(&self, name: &str) -> Option<Vec<u8>> {
        fs::read(self.folder.join("sets").join(format!("{name}.json"))).ok()
    }

    fn plant_unreadable(&mut self, id: &str) {
        let path = self.folder.join(format!("{id}.json"));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("entry"), b"locked").unwrap();
    }

    fn break_writes(&mut self) {
        let sets = self.folder.join("sets");
        if sets.exists() { fs::set_permissions(sets, fs::Permissions::from_mode(0o555)).unwrap(); }
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o555)).unwrap();
    }

    fn bytes(&self, id: &str) -> Option<Vec<u8>> {
        fs::read(self.folder.join(format!("{id}.json"))).ok()
    }

    fn open_reader(&self, id: &str) -> Option<fs::File> {
        Some(fs::File::open(self.folder.join(format!("{id}.json"))).unwrap())
    }

    fn residue(&self) -> Option<Vec<String>> {
        let mut entries: Vec<_> = fs::read_dir(&self.folder).ok()?
            .map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        entries.sort();
        Some(entries)
    }
}

impl Drop for FileHarness {
    fn drop(&mut self) {
        if !self.folder.exists() { return; }
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o755)).unwrap();
        let sets = self.folder.join("sets");
        if sets.exists() { fs::set_permissions(sets, fs::Permissions::from_mode(0o755)).unwrap(); }
        fs::remove_dir_all(&self.folder).unwrap();
    }
}
