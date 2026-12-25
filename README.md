# ccwkolib

Shared work-order state and lifecycle for Dan 1.x and Dan 2.x. Other tools are intended to opt in at build time and enable awareness through configuration.

The current Rust library provides scope path cleaning and checking, need-entry encoding, and need-log parsing. Work-order lifecycle, storage, gap derivation, the `ccwko` command, and the optional-use demonstration are specified but not yet implemented. See [SPEC.md](SPEC.md).
