use ccwkolib::{Ledger, Store};

pub trait StoreUnderTest: Sized {
    type Store: Store;

    fn new() -> Self;
    fn missing() -> Self;
    fn initially_exists() -> bool;
    fn ledger(&mut self) -> &mut Ledger<Self::Store>;
    fn plant_bytes(&mut self, id: &str, bytes: &[u8]);
    fn plant_torn(&mut self, id: &str);
    fn plant_torn_set(&mut self, name: &str);
    fn plant_set_bytes(&mut self, name: &str, bytes: &[u8]);
    fn set_bytes(&self, name: &str) -> Option<Vec<u8>>;
    fn plant_unreadable(&mut self, id: &str);
    fn break_writes(&mut self);
    fn bytes(&self, id: &str) -> Option<Vec<u8>>;
    fn open_reader(&self, _id: &str) -> Option<std::fs::File> { None }
    fn residue(&self) -> Option<Vec<String>> { None }

    fn store(&mut self) -> &mut Self::Store {
        match self.ledger() {
            Ledger::Enabled(store) => store,
            Ledger::Disabled => panic!("test store is disabled"),
        }
    }
}
