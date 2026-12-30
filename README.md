<img src="docs/assets/ccwkolib-hero.png" alt="Code Chi ccwkolib. Track each work order." width="100%">

<div align="center">

# Code Chi work-order library (ccwkolib)

**Keep one record of what changed, what passed and what reached the remote.**

[![Rust edition](https://img.shields.io/badge/Rust-2021-934b32)](crates/ccwkolib/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-success)](LICENSE.md)
[Specification](SPEC.md) · [Rust API](crates/ccwkolib/src/lib.rs) · [JSON CLI](crates/ccwko) · [Shared fixtures](crates/ccwkolib/tests/fixtures/README.md)

</div>

A worker finishes a change and its local tests pass. Has the change reached the parent branch? Did the tests cover the revision that landed? Has anyone checked what the remote actually holds?

`ccwkolib` records those answers separately. Rust applications can call the library directly. Python programs can use the optional native `ccwkolib` module in process; Python programs and shell scripts can also use **`ccwko`**, the JSON command-line client. These interfaces use the same Rust lifecycle rules; the CLI's arguments, JSON and exit codes are unchanged.

## Try the CLI

From the repository root, use a stable Rust toolchain and a POSIX shell. The example puts its records in a fresh temporary directory and leaves your repository untouched apart from Cargo build output.

```sh
cargo build --locked -p ccwko
store=$(mktemp -d)
target/debug/ccwko cut parser-17 --store "$store" --json \
  --group parser --goal "Handle an empty input" \
  --done-when "The empty-input regression passes" \
  --actor developer --at 2026-12-27T10:00:00Z
target/debug/ccwko show parser-17 --store "$store" --json
target/debug/ccwko list --store "$store" --json
```

`cut` creates the order. `show` returns its record, and `list` includes it among the open orders. A read requires an existing store. The first valid creation can initialize one.

A caller that tries to record a verified push immediately after creation gets a refusal. The record stays unchanged. See the [CLI transition tests](crates/ccwko/tests/cli_transitions.rs) for the JSON response and exit-code checks.

### Evaluate promotion eligibility

Continuing with the order and `$store` above, record a result and evaluate it against a small caller-supplied policy:

```sh
printf '%s\n' '{"transitions":{"zone":{"default":["zone-test"]}}}' > "$store-policy.json"
target/debug/ccwko result parser-17 --store "$store" --json \
  --result-id test-1 --name zone-test --outcome pass \
  --revision r1 --scope parser --at 2026-12-27T10:01:00Z --actor developer
target/debug/ccwko evaluate --store "$store" --json --order parser-17 \
  --transition zone --parent develop-1.0 --revision r1 --scope parser \
  --policy "$store-policy.json"
```

The evaluation returns `"ok": true`, `"eligible": true` and a `satisfied` verdict for `zone-test`. It reports the order's state as `cut`: recording and evaluating a result do not advance its lifecycle. An ineligible evaluation also exits successfully, so callers must check `eligible`.

Policy requirement alternatives and reporter keys must use the [§3 ID form](SPEC.md#3-the-work-order-record); whitespace is not trimmed, so an alternative such as `zone-test| review` is refused as `bad-policy`. When deciding results tie on both time and outcome, the first stored result wins; request-supplied results follow stored results in their supplied order.

### Track a feature and its dependencies

Cut a feature parent and direct children as ordinary work orders. For a child that needs another child, repeat `--depends-on` for each existing sibling producer. You can also record a discovered edge with `ccwko add-dependency B --depends-on A --at <time> --actor <actor>`. Query `ccwko feature P --store "$store" --json` to see children, each child's immediate predecessor as `attempt_of` (or null), unmet dependencies and `parent_ready`. A successful response can still have `parent_ready: false`; withdrawn children remain visible, and a withdrawn producer does not satisfy a dependency. Membership does not create a landing set or prevent independent children from closing.

A `close --clean-failed <error>` still closes its order. `ccwko cleanup-pending --store "$store" --json` lists outstanding failed cleanup; after completing it, record `ccwko cleanup-resolved B --at <time> --actor <actor> --store "$store" --json`. Resolution and repeated close preserve the original failure history. See [the feature contract](SPEC.md#9c-feature-children-dependencies-and-cleanup).

### Decide a numbered correction

Supply a JSON file with the original part's root, the rejected submission, revision, threshold and ordered rejection history:

```sh
printf '%s\n' '{"root":"parser-17","submission_id":"s1","attempt_of":null,"revision":"r1","threshold":4,"history":[]}' > correction.json
target/debug/ccwko correction --input correction.json --json
```

The store-free command proposes `parser-17-01` with disposition `issue`. It does not create a work order or dispatch anything; the caller keeps the history and acts on the answer. A saved decision replays unchanged, and at the threshold the disposition is `refer`. When cutting a feature-part successor, provide its immediate `--attempt-of`, group, parent and explicit dependencies. See [the correction contract](SPEC.md#9d-numbered-correction-decisions).

## What closes a work order?

A **zone** is the parent area where a team integrates a change. A work order ends there. Promotion of the parent to a wider release branch is a separate decision.

| Recorded state | What the caller has established |
| --- | --- |
| `cut` | The order has a goal and a completion condition. |
| `joined` | The change has landed in its parent. |
| `zone_tested` | Tests passed against the joined revision. |
| `pushed` | The revision read back from the remote matches the one pushed. |
| `closed` | The caller reported cleanup, including anything that prevented removal. |

An order can also be withdrawn before zone testing. Repeating a close or withdrawal preserves the original event. This lets an interrupted caller retry without duplicating history.

The caller runs tests, performs Git operations and removes the checkout. The library checks the supplied records and decides whether a transition is valid. It cannot independently verify a remote or run a test suite.

## Use the Rust library

Pin the integrated source in your application's `Cargo.toml`. The crate is available through Git and isn't published on crates.io.

```toml
[dependencies]
ccwkolib = { git = "https://github.com/codedaptive/ccwkolib", rev = "5048ea8bce84ed9187bbe9ff3083f0ba49849819" }
```

```rust
use ccwkolib::{cut, CutRequest, Report};

fn main() {
    let request = CutRequest {
        id: "parser-17".into(),
        group: "parser".into(),
        parent: None,
        dependencies: vec![],
        attempt_of: None,
        goal: Some("Handle an empty input".into()),
        done_when: Some("The empty-input regression passes".into()),
        declared_paths: vec!["src/parser.rs".into()],
        partners: None,
        folder: None,
    };
    let report = Report {
        actor: "developer".into(),
        at: "2026-12-27T10:00:00Z".into(),
        evidence: vec![],
    };
    let order = cut(&[], request, report).unwrap();
    assert_eq!(order.id, "parser-17");
}
```

## Use the native Python module

The private `ccwkolib-python` extension imports as `ccwkolib`, version `0.1.0`, on Python 3.11 or later. Its initial six operations are `open_orders`, `record_result`, `evaluate`, `close`, `cleanup_pending` and `cleanup_resolved`. They call Rust in process and return Python lists and dictionaries rather than CLI envelopes. See [the native interface contract](SPEC.md#9a-language-and-interface) for signatures, typed errors and result semantics. Importing does not open a store; evaluation without an order needs no store. An ineligible evaluation returns normally, so check `eligible`.

For offline, project-local use, build a wheel from the checkout with a staged Cargo cache, pinned maturin 1.9.4 and explicit absolute tool and artifact paths. No global installation is needed. From the repository root:

```sh
make -f native-package.mk native-wheel \
  PYTHON=/absolute/path/to/python3 MATURIN=/absolute/path/to/maturin \
  CARGO=/absolute/path/to/cargo CARGO_HOME=/absolute/path/to/staged-cargo-home \
  ARTIFACT_DIR=/absolute/path/outside/checkout
```

The command prints `WHEEL=<absolute path>`. To check it, run the following with that path; it creates an isolated virtual environment under the external artifact directory and installs the wheel without an index or dependencies:

```sh
make -f native-package.mk native-import \
  PYTHON=/absolute/path/to/python3 WHEEL=/absolute/path/to/ccwkolib.whl \
  ARTIFACT_DIR=/absolute/path/outside/checkout
```

Use a compatible wheel in a project's own virtual environment with `python -m pip install --no-index --no-deps /absolute/path/to/ccwkolib.whl`. Wheel tags determine interpreter and platform compatibility; the build config uses PyO3's `abi3-py311`, but a particular target is established by its built artifact and import check. The Rust integration remains optional and default-off as described in [§2](SPEC.md#2-optional-use-dark-by-default).

## Choose the pieces you need

- **Lifecycle** records transitions, failed landings and retries. Start with [the state model](crates/ccwkolib/src/lifecycle).
- **Scope** tracks declared paths and newly discovered needs. The [scope module](crates/ccwkolib/src/scope) reports gaps to the caller.
- **Landing sets** let related orders move together. See [membership and release rules](crates/ccwkolib/src/sets).
- **Storage** supports in-memory and atomic-file stores. The [optional ledger example](crates/ccwkolib/examples/dark_modes) shows how a consumer can compile the integration out, leave it disabled or enable it.
- **Promotion policy** records append-only results and evaluates caller-supplied policy against a transition, parent, scope and revision keys. `ccwko result` records a result on an order; `ccwko evaluate` can evaluate supplied results without opening a store, or include an order's results. Evaluation reports missing, failed, held and stale requirements, but runs no tests and does not enforce promotion. An ineligible evaluation still exits successfully: callers must check `eligible`, not just the exit code. See [the policy contract](SPEC.md#9b-promotion-policy) and [shared promotion fixtures](crates/ccwkolib/tests/fixtures/promotion/README.md).

The [specification](SPEC.md) includes work in progress. The pinned revision above covers the lifecycle API, CLI examples and shared promotion-policy evaluator.

## Build and contribute

```sh
cargo fetch --locked
make test GROUP=all
make check
make clean
```

The Make checks use the local Cargo cache. For an individual tier, use `make test GROUP=unit` or `make test GROUP=integration`. The optional `make tingclean` removes Ting indexes separately.

For a change to a transition, include the starting state, the supplied evidence and the expected result. Add a [shared fixture](crates/ccwkolib/tests/fixtures) when multiple clients need to agree on the answer.

## The Code Chi family

| Library | Use it for |
| --- | --- |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | Reading and writing version-control data |
| [ccsrvlib](https://github.com/codedaptive/ccsrvlib) | Server and database infrastructure |
| [ccutillib](https://github.com/codedaptive/ccutillib) | Installation descriptors and platform selection |

## License

Copyright © 2026 Codedaptive. Distributed under the [MIT License](LICENSE.md).
