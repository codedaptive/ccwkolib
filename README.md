<img src="docs/assets/ccwkolib-hero.png" alt="Code Chi ccwkolib. Track each work order." width="100%">

<div align="center">

# Code Chi work-order library (ccwkolib)

**Keep one record of what changed, what passed and what reached the remote.**

[![Rust edition](https://img.shields.io/badge/Rust-2021-934b32)](crates/ccwkolib/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-success)](LICENSE.md)
[Specification](SPEC.md) · [Rust API](crates/ccwkolib/src/lib.rs) · [JSON CLI](crates/ccwko) · [Shared fixtures](crates/ccwkolib/tests/fixtures/README.md)

</div>

A worker finishes a change and its local tests pass. Has the change reached the parent branch? Did the tests cover the revision that landed? Has anyone checked what the remote actually holds?

`ccwkolib` records those answers separately. Rust applications can call the library directly. Python programs and shell scripts can use **`ccwko`**, the JSON command-line client. Both use the same lifecycle rules.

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

## Try the CLI

From the repository root, use a stable Rust toolchain and a POSIX shell. The example puts its records in a fresh temporary directory and leaves your repository untouched apart from Cargo build output.

```sh
(
set -eu
cargo build --locked -p ccwko
store=$(mktemp -d)
target/debug/ccwko cut parser-17 --store "$store" --json \
  --group parser --goal "Handle an empty input" \
  --done-when "The empty-input regression passes" \
  --actor developer --at 2026-12-27T10:00:00Z
target/debug/ccwko show parser-17 --store "$store" --json
target/debug/ccwko list --store "$store" --json
)
```

`cut` creates the order. `show` returns its record, and `list` includes it among the open orders. A read requires an existing store. The first valid creation can initialize one.

A caller that tries to record a verified push immediately after creation gets a refusal. The record stays unchanged. See the [CLI transition tests](crates/ccwko/tests/cli_transitions.rs) for the JSON response and exit-code checks.

### Evaluate promotion eligibility

From the repository root, build the client, create a disposable store, then record a result and evaluate it against a small caller-supplied policy:

```sh
(
set -eu
cargo build --locked -p ccwko
work=$(mktemp -d)
store="$work/store"
target/debug/ccwko cut parser-17 --store "$store" --json \
  --group parser --goal "Handle an empty input" \
  --done-when "The empty-input regression passes" \
  --actor developer --at 2026-12-27T10:00:00Z
printf '%s\n' '{"transitions":{"zone":{"default":["zone-test"]}}}' > "$work/policy.json"
target/debug/ccwko result parser-17 --store "$store" --json \
  --result-id test-1 --name zone-test --outcome pass \
  --revision r1 --scope parser --at 2026-12-27T10:01:00Z --actor developer
target/debug/ccwko evaluate --store "$store" --json --order parser-17 \
  --transition zone --parent develop-1.0 --revision r1 --scope parser \
  --policy "$work/policy.json"
)
```

The evaluation returns `"ok": true`, `"eligible": true` and a `satisfied` verdict for `zone-test`. It reports the order's state as `cut`: recording and evaluating a result do not advance its lifecycle. An ineligible evaluation also exits successfully, so callers must check `eligible`.

Policy requirement alternatives and reporter keys must use the [§3 ID form](SPEC.md#3-the-work-order-record); whitespace is not trimmed, so an alternative such as `zone-test| review` is refused as `bad-policy`. When deciding results tie on both time and outcome, the first stored result wins; request-supplied results follow stored results in their supplied order.

### Track a feature and its dependencies

A feature parent and its direct children are ordinary work orders. Children can declare dependencies on sibling producers, including dependencies discovered later. Feature queries report children, their immediate predecessors, unmet dependencies and parent readiness. Withdrawn children remain visible, and a withdrawn producer does not satisfy a dependency. Membership does not create a landing set or prevent independent children from closing.

A reported cleanup failure does not prevent closure. Callers can list outstanding failures and record their resolution; resolution and repeated close preserve the original failure history. See [the feature contract](SPEC.md#9c-feature-children-dependencies-and-cleanup).

### Decide a numbered correction

Supply a JSON file with the original part's root, the rejected submission, revision, threshold and ordered rejection history:

```sh
(
set -eu
cargo build --locked -p ccwko
work=$(mktemp -d)
printf '%s\n' '{"root":"parser-17","submission_id":"s1","attempt_of":null,"revision":"r1","threshold":4,"history":[]}' > "$work/correction.json"
target/debug/ccwko correction --input "$work/correction.json" --json
)
```

The store-free command proposes `parser-17-01` with disposition `issue`. It does not create a work order or dispatch anything; the caller keeps the history and acts on the answer. A saved decision replays unchanged, and at the threshold the disposition is `refer`. When cutting a feature-part successor, provide its immediate `--attempt-of`, group, parent and explicit dependencies. See [the correction contract](SPEC.md#9d-numbered-correction-decisions).

## Use the Rust library

Add [ccwkolib from crates.io](https://crates.io/crates/ccwkolib) to your Rust application:

```sh
cargo add ccwkolib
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

## Choose the pieces you need

- **Lifecycle** records transitions, failed landings and retries. Start with [the state model](crates/ccwkolib/src/lifecycle).
- **Scope** tracks declared paths and newly discovered needs. The [scope module](crates/ccwkolib/src/scope) reports gaps to the caller.
- **Landing sets** let related orders move together. See [membership and release rules](crates/ccwkolib/src/sets).
- **Storage** supports in-memory and atomic-file stores. The [optional ledger example](crates/ccwkolib/examples/dark_modes) shows how a consumer can compile the integration out, leave it disabled or enable it.
- **Promotion policy** records append-only results and evaluates caller-supplied policy against a transition, parent, scope and revision keys. `ccwko result` records a result on an order; `ccwko evaluate` can evaluate supplied results without opening a store, or include an order's results. Evaluation reports missing, failed, held and stale requirements, but runs no tests and does not enforce promotion. An ineligible evaluation still exits successfully: callers must check `eligible`, not just the exit code. See [the policy contract](SPEC.md#9b-promotion-policy) and [shared promotion fixtures](crates/ccwkolib/tests/fixtures/promotion/README.md).

See the [specification](SPEC.md) for the full contracts.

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
