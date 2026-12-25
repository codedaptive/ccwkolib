# ccwkolib

Shared work-order state and lifecycle for Dan 1.x and Dan 2.x. Other tools are intended to opt in at build time and enable awareness through configuration.

The current Rust library provides work-order records and lifecycle transitions, scope and gap operations, landing sets, and a dark-by-default ledger interface over a store. It includes in-memory and atomic-file stores. An isolated `dark_modes` example demonstrates the compiled-out, off and enabled paths using the in-memory store. Language-neutral fixtures and their source mapping are in `crates/ccwkolib/tests/`; the fixture driver runs applicable cases and accounts for the remaining cases under named skip rules.

See [SPEC.md](SPEC.md) for the store contract and the remaining specified behaviour.
