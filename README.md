# ccwkolib

Shared work-order state and lifecycle for Dan 1.x and Dan 2.x. Other tools are intended to opt in at build time and enable awareness through configuration.

The current Rust library provides work-order records and lifecycle transitions, scope and gap operations, and a dark-by-default ledger interface over a caller-supplied store. An isolated `dark_modes` example demonstrates the compiled-out, off and enabled paths using an in-memory stand-in. Language-neutral fixtures and their source mapping are in `crates/ccwkolib/tests/`; the fixture driver runs applicable cases and accounts for the remaining cases under named skip rules.

The atomic-file store, landing sets and `ccwko` command are specified but not yet implemented. See [SPEC.md](SPEC.md).
