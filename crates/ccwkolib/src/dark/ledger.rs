#[derive(Debug, PartialEq)]
pub enum Ledger<S> {
    Disabled,
    Enabled(S),
}
