---
version: v0.1
status: draft
owner: Ccwkolib-Designer
---

# ccwkolib specification

ccwkolib keeps one authoritative record of each work order: its identity, its declared and discovered scope, its
partners, its landing-set membership, and the transitions that have actually happened to it. Dan 1.x and Dan 2.x are
its required consumers. It records verified outcomes. It does not schedule, decide, run tools, or touch version
control.

Sections marked **OPEN** wait on a ruling. Everything else is decided by this draft and by `team/MISSION.md`.

## 1. Boundaries

| Owner | Owns | Never in ccwkolib |
|---|---|---|
| ccwkolib | Work-order identity, record, lifecycle state and history, scope and gaps, partners as data, landing-set membership, evidence links, result records, promotion eligibility against a given policy (§9b), the store contract | |
| Dan 1.x / 2.x, Duan | Scheduling, people, whether to combine work, cut/join/close execution, zone tests, push and read-back, squash, land, publish, hotfix, promote, findings and reviews, the repository policy text, and whether to act on an eligibility answer | Enforcement, workflow execution |
| Wuji | Checkouts, sparse paths, ancestry and reachability, save, conflicts, joins, push, op log, undo, repository recovery | Git types (`Oid`), ref names, trailers, sparse-checkout rules |
| Jin / Ting | Test selection, code intelligence | Receipts, covers, overlap queries |

Duan is a third Code Chi workflow client, named by creator #673 as a consumer of the §9b evaluator. No Duan team is
active yet (creator, 2026-12-27 21:39); the `ccwko evaluate` contract, which needs no store, is kept for it to adopt later.

Release-line ownership is undecided and stays with Wuji until Bob rules. This spec says nothing about it.

Revisions, branches and change ids enter ccwkolib only as opaque text the caller observed. ccwkolib never checks
them against a repository.

## 2. Optional use (dark by default)

1. **Compiled out.** Every non-Dan consumer builds and behaves the same without ccwkolib.
2. **Compiled in, off (the default).** No configuration is required, no store is created or opened, no service is
   contacted, no credentials are read, and no work-order terms appear in the host's output. Every entry point
   returns "disabled" without side effects.
3. **Enabled.** Only by explicit configuration naming the store.

One isolated example demonstrates all three. It changes no other tool. The Rust `examples/dark_modes` example uses
an in-memory stand-in; the off mode does not call the store connector. `ledger_open` requires a nonblank store name
when enabled, and `ledger_cut`, `ledger_apply` and `ledger_need` return disabled without store access when off.

Test cases: `disabled_entry_points_touch_no_store`, `disabled_needs_no_configuration`,
`enabled_requires_explicit_store`, `example_compiled_out_off_and_on`.

## 3. The work-order record

| Field | Meaning | Source |
|---|---|---|
| `id` | Work-order identity, unique in the store ignoring letter case, independent of any branch or folder. It is 1-128 ASCII letters, digits, `.`, `_` or `-`, and does not start with `.`; anything else is refused with `bad-id`. An id that differs from a stored one only in case is refused with `id-clash`, on every disk. | Dan `wo`; Wuji `request` |
| `group` | Caller-defined grouping (Dan: the zone). No fixed hierarchy. | Dan `zone`; Wuji `zone` |
| `parent` | Optional link to another work order; feature membership uses this link (§9c) | Wuji `FolderRecord.parent` |
| `dependencies` | Direct producer work-order ids for a feature child; absent reads as empty (§9c) | Feature graph |
| `attempt_of` | Optional link to the work order this one retries | Wuji folders attempts (d0152587d, pending read) |
| `goal`, `done_when` | The cut's goal and completion condition | Dan 2.x SPEC v5.5 §4 |
| `declared_paths` | Scope declared at the cut | Wuji `work_order_paths` |
| `needs` | Append-only discovered-scope entries (§6) | Wuji `NeedRecord`, need log |
| `partners` | Partner references (§7) | Wuji `RequestPartner`; Dan `partners` |
| `folder` | Opaque reference to the caller's checkout, if any | Dan `tree` / `workspace` |
| `state` | Current lifecycle state (§4) | replaces Dan's implicit keys |
| `history` | Ordered transitions (§4), each with time, actor and evidence | Dan `retired`, `removed_by`, `folder_removed` |
| `evidence` | Links to results the caller verified (test run, push read-back, review) | Dan 2.x `records/`; Wuji `land/evidence` |
| `results` | Append-only promotion results, each `{id, name, outcome, revision, scope, at, actor, evidence, supersedes}` (§9b); absent reads as empty | Wuji evidence records; Dan `records/evidence.py` |

Dropped from the sources: Wuji `FolderRecord.base` and `kind` (Git and checkout), the stored `NeedRecord.gap`
boolean (derived, §6), Dan's `v55_set`, `merge_parents`, `held` as a record key (Dan's queue policy), and the
`.landed.json` / `.retired.json` file-name convention (state lives in `state`).

Every time is UTC text in exactly the form `YYYY-MM-DDTHH:MM:SSZ` (no fractional seconds, no offset), so text order
is time order. The time must also be a real instant in the proleptic Gregorian calendar, so the 400-year leap rule applies to every year from 0000 (a leap
year). The day must exist in its month,
with February 29 only in leap years. The hour runs 00-23, and minutes and seconds 00-59, with no leap second. A
caller-reported time in any other form, or one that names a date that does not exist, is refused with `bad-time`; a
blank or absent one with `evidence-missing`. Test cases: `time_in_fixed_form_accepted`,
`fractional_or_offset_time_refused`, `blank_time_is_evidence_missing`, `impossible_date_refused` (2026-02-30,
2026-04-31), `leap_day_only_in_leap_year` (2028-02-29 accepted, 2026-02-29 refused).

The report validator checks calendar validity as well as the fixed byte layout and time ranges. A blank time or actor
is refused before the time-format check.

## 4. Lifecycle

States: `cut`, `joined`, `zone_tested`, `pushed`, `closed`, `withdrawn`.

| Transition | From | Requires (caller-verified evidence) |
|---|---|---|
| cut | (none) | goal and done_when present |
| join | cut | the join outcome the caller observed |
| zone_test_pass | joined | a passing zone-test result for the joined revision |
| push_verified | zone_tested | the pushed revision and the matching remote revision read back |
| close | pushed | folder removal outcome (`removed`, or `kept` with the entries that blocked it) |
| close (repeat) | closed | none; the order is left unchanged and any missing set release and end is completed (§8 rule 4) |
| withdraw | cut, joined | reason and actor |
| withdraw (repeat) | withdrawn | none; the order is left unchanged and any missing set release and end is completed (§8 rule 4) |

Rules:
1. A transition not in the table is refused, and the record is unchanged. A second `join` on a joined work order is
   refused at the record. This is the repeated-join fix. A repeated `close` and a repeated `withdraw` are the two
   repeats that succeed. Each changes nothing on the order (no second history entry; the first evidence and time
   stand), so a caller retrying after a crash gets exit 0, and the repeat repairs a set release left missing
   (§8 rule 4).
2. `close` follows `push_verified` immediately, never waits for integration, and is the only way to `closed`. A kept
   folder still closes the work order; the history names what was kept. A failed completion clean also closes it,
   with the clean's failure recorded as close evidence. Dan 2.x leaves such an order open
   (`clean_failure_leaves_order_open_dan2x`), and that behaviour is not carried over. Nothing waits on a manual
   removal. This is the delayed-removal fix.
3. A fix after `closed` is a new work order.
4. A failed landing reported by the caller is recorded as a priority-one event in history. It stays open, and the
   open-failures query returns it, until one of these clears it:
   - on an order that is not closed when the entry is recorded: a later `push_verified` or `withdraw` on the same
     order;
   - once the order is closed: the cut of a new work order whose `attempt_of` names it clears every failure still
     open on it that was recorded at or before that successor's cut time (`failure.at <= successor cut at`), whether
     before or after the close. A failure recorded after the successor's cut stays open until a later successor
     clears it.
   Each clearing entry is judged at the moment it is recorded. A failure cleared by a push stays cleared when the order
   later closes. Any later entry that is not one of these leaves the failure open; "open" never means "the last history entry".
   A cleared failure stays in history.
5. A closed or withdrawn record stays readable. A recut is a new work order whose `attempt_of` names its
   predecessor; ids are never reused.
   - With no `attempt_of`, no predecessor is read.
   - If `attempt_of` names an id the store does not hold, or a record in another group, the cut is refused with the
     rule named.
   - If `attempt_of` names an order that is neither closed nor withdrawn, the cut is refused (`attempt-still-open`).
     So every successor is cut after its predecessor ends.
   - If the predecessor is in the same group and has a join in its history, the cut's partners default to the
     predecessor's partners, in order. Partners given in the cut replace that default.
   - If the predecessor never joined, nothing is read and the cut proceeds.

Test cases, with their source:
- `second_join_is_refused` (Dan 1.x patrol vs 2.x patrol divergence, `lib/dan/patrol/work_order_records.py`)
- `join_keeps_record_in_place` (Dan 2.x folders: "Join leaves the request folder and its record in place",
  `test_land_folders_remove_joined.py::test_join_keeps_folder`)
- `close_requires_push_read_back` (Dan 2.x folders: "A passing zone removes its joined folders only after pushing
  its commit and reading back the matching remote SHA", `test_land_folders_zone_push.py::test_land_zone`)
- `close_with_kept_folder_still_closes` (Dan 1.x `retirement.py::_retire` kept-folder branch)
- `second_close_keeps_saved_record`: succeeds with the order byte-for-byte unchanged (Dan 2.x folders: "A second
  retirement keeps the saved record",
  `test_land_folders_retire_request.py::test_second_retire_keeps_existing_record_and_input`)
- `cut_refuses_missing_goal_or_done` (Dan 2.x wo_trees, `test_landing_request_guards.py::test_missing_metadata_precedes_folder_creation`)
- `recut_cannot_replace_record` (Dan 2.x wo_trees, `test_landing_request_guards.py::test_recut_cannot_replace_or_move_a_folder`)
- `recut_reads_predecessor_partners` (Dan 2.x 70f2c0d94 `membership.py:150-162` `_cut_partners`, which finds the
  predecessor by reusing the wo name; here the link is `attempt_of`)
- `recut_without_attempt_reads_nothing`
- `recut_unknown_or_foreign_attempt_refused`
- `recut_of_open_order_refused`
- `recut_unjoined_predecessor_reads_nothing`
- `recut_given_partners_win`
- `failed_landing_is_priority_one`
- `failure_cleared_by_later_push_verified`
- `failure_cleared_by_withdraw`
- `closed_order_failure_cleared_by_successor_cut`
- `failure_stays_open_after_other_entries`
- `failure_cleared_by_push_stays_cleared_after_close`
- `failure_before_close_cleared_by_successor`
- `failed_clean_still_closes_with_evidence`

The Rust slice provides `cut`, `apply`, `record_failed_landing` and `open_failures` over work-order values. `cut`
refuses a successor whose predecessor is still open, so successors created through it cannot precede the predecessor's
end. For successor clearing, `open_failures` compares each failure's time text lexicographically with the successor's
first cut-entry time; equal text counts as cleared, and a successor with no cut entry clears nothing. The ledger wraps
cut, transition and need operations over the caller's store; a refused operation does not write an updated record.
For a repeated withdraw, `apply` validates the report time and actor, then returns the unchanged order without
checking the reason; the ledger completes any missing set release and end. A withdraw on a closed order or a close
on a withdrawn order is refused. The library provides both in-memory and atomic-file implementations of the store
interface.

## 5. Store contract

One interface; implementations behind it: an atomic-file store and an in-memory stand-in. One contract test suite
runs against both.

1. A write replaces the whole record atomically: a reader sees the old record or the new one. The atomic-file store
   writes and flushes a temporary file, then renames it into place, and answers success once the rename succeeds.
   The folder flush after the rename is best effort, so a power loss right after a success can lose that last
   write. That is accepted: every transition can be retried, and a repeated close repairs (§4).
   A read that finds a record file whose stored id does not match the asked id treats it as absent. A write onto a
   slot whose file holds a different id is refused as a store fault (exit 5, reason `foreign-record`) and nothing
   is overwritten.
   The id form (§3) is checked by the library before any store call, so every caller through the library or
   `ccwko` gets `bad-id` (exit 3). A store read is total: an id outside the form names no record and is absent.
   (`store_read_of_bad_id_is_absent`, run against both stores)
   (Dan 1.x/2.x `records.py::save_record`)
2. A list of records skips a record that vanished or is torn, and raises any other access error. A read of one
   named record that is torn raises; a named record that is absent is reported as not found.
   (Dan `records.py::open_records`; Dan 2.x folders: "Cleanup skips torn or vanished records and propagates access
   errors"; `records_torn_single_read_is_raised_dan2x`)
3. A failed transition leaves the prior record byte for byte. (Dan 2.x folders:
   `test_land_folders_wo_cut_folder.py::test_add_failure_restores_exact_prior_bytes`;
   `test_landing_interrupted_work.py::test_retirement_saves_before_removing_live_record`)
4. A batch write that stops returns the records it completed together with the error. (Wuji
   `crates/wuji-types/src/recover_stopped.rs` at d0152587d, `RecoverStopped { closed, error }`)
5. Concurrency: **OPEN** (§11).
6. An order's `results` (§9b) are part of its record, so appending a result is one whole-record write under rule 1:
   a reader sees the record with or without the new result, never part of it.

The Rust `Store` trait exposes `exists`, `create_if_missing`, `read_all`, `read_all_strict`, `read`, `write`, `read_sets`, `read_set`,
`write_set`, `hold` and `write_batch`. `hold` runs a closure with
mutable access to the store; ledger cut, apply and need hold it across their reads and writes. `FileStore` uses a
`.lock` file for this hold; `MemoryStore` runs the closure directly. This does not settle the broader concurrency
question. `write_batch` writes in order and, on the first error, returns `StoppedBatch` with the completed records
and the error. Store errors have `Torn`, `Access` or `Io` kinds and a reason; an absent named record is `None`.

`FileStore::open` creates nothing and accepts a missing folder; reads of a missing store fail. The ledger cut checks
the cut against the existing records (or an empty store if missing), calls `create_if_missing` after the check succeeds,
and checks again under the store hold before writing. The file implementation creates the folder and lock as needed;
the in-memory implementation reports the store present and its creation call does nothing.
Order records are JSON files named `<id>.json`; set records are in `sets/<name>.json`, separate from orders. Writes
use a temporary file in the same folder. The in-memory store keeps sets separately from orders and exposes its records,
an optional write fault and a successful-write counter for callers and tests. The isolated dark-modes example uses this library implementation.

Test cases: `write_is_atomic`, `bad_id_refused`, `store_read_of_bad_id_is_absent`, `id_case_clash_refused`, `mismatched_id_file_reads_absent`, `write_onto_foreign_record_refused`,
`torn_record_is_skipped`, `torn_named_record_raises`, `access_error_is_raised`,
`failed_transition_keeps_prior_bytes`, `stopped_batch_returns_completed`.

## 6. Scope and gaps

1. A declared or needed path is clean relative text: trailing slash removed; `.`, `..`, empty components and line
   breaks refused; the whole tree (`.`) refused as a need; dot-names such as `.github` kept.
2. Paths in one call are deduplicated after cleaning, first occurrence kept, order given kept. An empty call is
   refused. All refusals are reported, not only the first.
3. A need entry records time, path and actor. The log is append-only: an entry is appended even when the declared
   scope covers the path, and again when the path was needed before. Wuji adds nothing for a path already needed
   (f881eadc5 `crates/folders/src/need/add_needed_tests.rs::a_path_already_needed_answers_none`); that is not carried over. Repeat needs are history, and §6 rule 4
   deduplicates them on read.
4. Gaps are derived at read time: needed paths not in the declared paths, each once at its first need, in need order.
   Nothing stores a gap flag.
5. The need log holds one entry per line. A blank line (empty or only whitespace) is skipped and not counted. Any
   other line reads as an entry only when it is a single JSON object with exactly the keys `time`, `path` and
   `actor`, each once, each a string. Anything else is counted as unreadable: bad or torn JSON, a non-object, a
   missing, repeated or extra key, a non-string value, or trailing text after the object. The lines after it are
   still read. (Wuji f881eadc5 `parse_need_log.rs` applies the same exact-keys rule to its six-key record.)

The current Rust scope slice provides path cleaning and checking, need-entry encoding and need-log parsing, need
appending and gap derivation. `clean_path` accepts `.` for declared scope; `need_path` refuses the whole tree.
`check_paths` returns distinct refusals by input path in first-seen order if any path is refused. The need-line encoder
writes the string fields `time`, `path` and `actor` as JSON, without a terminating newline. The parser retains valid
entries in order; a final valid line need not end in a newline.

Source: Wuji f881eadc5 `crates/wuji-types/src/folders/{need_path,check_need_paths,gaps}.rs`,
`crates/folders/src/need/{need_paths,add_needed,need_record_for,encode_need_line,parse_need_log}.rs`. The one rule
replaces Wuji's two gap computations and its two ordering rules.

Test cases (ported from the Wuji tests of the same files): `clean_path_as_is`, `trailing_slash_removed`,
`line_break_refused`, `parent_component_refused`, `whole_tree_refused`, `dot_name_kept`,
`dedupe_keeps_first_and_order`, `empty_call_refused`, `every_refusal_reported`, `gaps_exclude_declared`,
`gaps_keep_need_order`, `need_on_declared_path_is_kept`, `repeat_need_is_appended`, `gaps_list_repeat_need_once`, `need_line_round_trip`, `torn_need_line_counted`.

## 7. Partners

A partner reference is `{group, work_order (optional), observed_revision (text)}`.

1. ccwkolib stores what the caller observed at cut or join. It does not check reachability, compute omissions, or
   replay anything; those are Wuji's.
2. Partner order is kept as given.
3. A partner cut records the observed partner merge as both the base and the group boundary.

Source: Wuji d0152587d `crates/wuji-types/src/folders/{request_partner,recorded_base}.rs`; behaviour reference only
`crates/join/src/{cut_partner_side,read_sides}.rs`. Dan 2.x folders conditions.

Test cases: `partner_order_kept` (`test_landing_publish_moves.py::test_landing_set_keeps_partner_order`),
`partner_merge_is_base_and_boundary` (`test_land_folders_wo_cut_folder.py::test_partner_merge_becomes_both_recorded_boundaries`),
`observed_revision_is_opaque_text`. This is the omitted-partner fix: the observed revision is recorded at the cut and
read back by every later step, so no step reconstructs it.

## 8. Landing sets

A landing set is `{name, members: ordered [{group, work_order, released_at}], named_at, squashed: {group: change_id},
ended_at}`. `released_at` and `ended_at` are ISO 8601 times, absent until they happen. An ended set stays readable.

1. A set needs at least two members; a group is in one set at a time. A set name follows the §3 id form and is
   refused with `bad-id` otherwise.
2. Each member is released when its work order closes; the set ends at its last member's close; a released member
   stays released. (SPEC v5.5 §17 step 8, ADR 0261, per Designer-Dan.) Two source behaviours are about to change and
   are not carried over: the older end-at-publication code, and the manual set end that releases every member at
   once (Dan 1.x and 2.x `set_command.py` `--end`, `sets.py::end_set`). A manual end in ccwkolib records the end and
   releases only the members still open, leaving the ones already released as they are.
3. Ending is repeatable: `set-end` on an ended set succeeds and changes nothing. `set-end` on a set that was never
   named exits 4 (not found) and creates nothing. Naming a set under the name of an ended set replaces it, and the
   replacement is kept. Naming over a set that has not ended is refused with `set-open`, record unchanged, so no
   open member silently leaves its set.
4. The library's `close` and `withdraw` transitions each release the order's membership and, when that leaves no open member,
   sets `ended_at`. The order and its set change in one command. If the store cannot write both atomically, it
   writes the order's close first and the set second. A reader may then briefly see a closed order whose
   membership is not yet released, but never an ended set with an open member: a set that ends early could let
   its partners land apart, while a late release only delays the end. A `close` on an order that is already closed
   leaves the order unchanged and completes any release and end still missing, so a retried close repairs the gap.
5. A `join` of an order that belongs to a set must name that set, and is checked against the recorded set; Dan
   still runs the join (§1). The join is refused, record unchanged, with `set-ended` when the named set has ended,
   and with `set-mismatch` when the named set does not exist or does not list this order among its members. A
   renamed set or a changed member list since the cut lands in one of these two refusals. The check compares the
   join's partners with the set's other members, group by group: each other member group must appear among the
   partners and no partner group may be outside the set. Where a partner names a work order, that order must be the
   member's own work order or a successor of it: any order whose `attempt_of` chain, walked within the same group,
   reaches the member's order, however many retries deep. The chain cannot loop, because `attempt_of` may name
   only an order that already exists and has ended (§4 rule 5). A partner naming a work order the store does not
   hold, or one off the chain, is `set-mismatch`. The join's observed
   partners keep the order given (§7 rule 2). These are record-consistency checks, not join policy: they keep a join
   from recording partners the set no longer has, which is the omitted-partner defect.

The Rust ledger provides `ledger_set_name`, `ledger_set_end`, `ledger_set` and `ledger_set_holding`, with set
records persisted by either store. Set entry points return disabled without store access when the ledger is off.
Set times use the same calendar validation as reported work-order times (§3). Both stores refuse a `write_set` onto
a slot holding a differently named set with the `foreign-record` store fault. The ledger reads partner retry chains
for join checks only when a set is named, and does not read the member's own order for that check.

Dan 2.x fixture `sets_end_absent_set_creates_nothing_dan2x` answers "already ended" for an absent set because Dan
deletes ended sets. Here an ended set is kept, so Dan's "already ended" is the ended-set case above, and "absent"
means never named.

Source: Dan 1.x 91d8e7e9b and Dan 2.x 70f2c0d94 `lib/dan/landing/folders/{sets,set_command,membership}.py`.

Test cases: `end_set_is_repeatable` (`test_land_folders_end_set.py::test_end_reports_each_release_and_is_repeatable`),
`end_absent_set_creates_nothing` (`::test_end_without_set_file_does_not_create_one`), `replacement_set_kept`
(`::test_end_keeps_replacement_with_same_name`), `member_released_at_close`, `set_ends_at_last_close`,
`released_member_stays_released`, `group_in_one_set_only`, `set_needs_two_members`,
`manual_end_releases_only_open_members`, `set_end_on_ended_set_changes_nothing`, `set_end_never_named_not_found`,
`close_releases_member_and_ends_set_at_last`, `retried_close_completes_missing_release`, `ended_set_never_has_open_member`, `bad_set_name_refused`,
`join_refuses_ended_set` (Dan 2.x fixture of the same name), `join_refuses_changed_members` and
`join_refuses_renamed_set` (Dan 2.x fixtures, both as `set-mismatch`), `join_preserves_resolved_partner_order`
(the partner work order is a successor of the member's), `join_partner_order_unrelated_to_member_refused`, `join_partner_retry_of_retry_accepted`,
`join_partner_unknown_order_refused`,
`naming_over_open_set_refused`, `naming_over_ended_set_replaces`, `withdraw_releases_member_and_ends_set_at_last`, `retried_withdraw_completes_missing_release`.

## 9. Queries

Open work orders by group; a work order's state and history; gaps for a work order; the set holding a group; open
failed landings.

## 9a. Language and interface

Rust ccwkolib owns the work-order rules and store. The optional native Python module ccwkolib calls the public Rust API in process for open orders, result recording, evaluation, close and cleanup. The ccwko CLI remains available for agents, diagnostics and scripts with unchanged arguments, JSON and exit codes. Neither interface implements policy or retries through the other.

The private `ccwkolib-python` extension distributes and imports as `ccwkolib` version `0.1.0`, for Python 3.11 and later. Its initial surface is:

```python
open_orders(store) -> list[dict]
record_result(store, order, *, result_id, name, outcome, revision, scope, at, actor, evidence=(), supersedes=None) -> dict
evaluate(*, transition, parent, scope, revision, policy_json, revision_of=None, results_json=None, order=None, store=None) -> dict
close(store, order, *, at, actor, removed=False, kept=None, clean_failed=None, evidence=()) -> dict
cleanup_pending(store) -> list[dict]
cleanup_resolved(store, order, *, at, actor, evidence=()) -> dict
```

These calls return native lists and dictionaries, not CLI envelopes; evaluation has no `ok` field and includes `state` only when an order is supplied. An ineligible evaluation is a successful return; inspect `eligible`. Strings are UTF-8; `evidence` and `kept` are ordered sequences of strings, and `revision_of` maps strings to strings. `policy_json` and `results_json` are JSON text, not paths. Supply `order` and `store` together or neither; importing the module and evaluating without an order open no store. Close takes exactly one of `removed=True`, nonempty `kept`, or `clean_failed`. Close and cleanup resolution record caller-reported outcomes; they do not perform cleanup. Exact result retries and repeated close or cleanup resolution retain their existing §9b and §9c behavior.

Python call-shape and type errors raise `TypeError`. Invalid argument combinations raise `UsageError` (`ValueError`); domain refusals raise `RuleError` (`ValueError`) with `rule`; a missing order raises `NotFoundError` (`LookupError`); and a store fault raises `StoreError` (`OSError`) with `kind` of `torn`, `access`, or `io`. These module exceptions expose `reason`. The Rust compiled-out, default-off and enabled modes remain as specified in §2.

`ccwko` accepts `--store <folder>` for store-backed commands and `--json`; it emits JSON even without `--json`. It implements `cut`, `join`,
`zone-test-pass`, `push-verified`, `close`, `withdraw`, `need`, `fail-landing`, `show`, `list`, `failures`, `set-name`,
`set-end`, `result`, `evaluate`, `feature`, `add-dependency`, `cleanup-pending`, `cleanup-resolved` and `correction` (promotion in §9b; feature and cleanup in §9c; correction in §9d). `set-name` takes repeated `--member <group>/<work_order>` arguments and `--at`; `set-end` takes `--at`.
`list --set <name>` reads a set with its members' records, and `join --set <name>` names the set for the join.
The library provides the read, list, set-member and failure ledger calls that the command maps.

1. **Transitions.** One command per transition in §4 (`cut`, `join`, `zone-test-pass`, `push-verified`, `close`,
   `withdraw`) plus `need`, `set-name`, `set-end` and `fail-landing <id>` (time, actor and evidence of a failed
   landing, recorded per §4 rule 4). Each records a verified event the caller reports; none runs a
   version-control operation. A refused transition exits non-zero with `{"ok": false, "rule": ..., "reason": ...}`
   and the record is left unchanged.

   Exit codes. These are ccwko's own; Dan's 1, 2, 3, 5 and 6 are not carried over, and 6 (folder kept) has no
   counterpart because a kept folder still closes.

   | Code | Meaning |
   |---|---|
   | 0 | Done; the answer has `"ok": true` |
   | 2 | Usage: unknown command, bad or missing arguments |
   | 3 | Refused by a rule; the record is unchanged and the answer names the `rule` |
   | 4 | Not found: the named work order or set is not in the store |
   | 5 | Store fault: a torn named record, or an access or write error; the answer names the error |

   Rule ids are stable kebab-case names: `transition-not-allowed`, `already-joined`, `record-exists`,
   `missing-goal-or-done`, `attempt-unknown`, `attempt-other-group`, `attempt-still-open`, `bad-path`, `no-paths`, `set-too-small`,
   `group-in-other-set`, `evidence-missing` (a required evidence field, time or actor is blank or absent),
`store-not-named` (enabled with no store named), `bad-time` (a reported time not in the §3 form), `bad-id` (an id outside the §3 form), `id-clash` (an id equal to
a stored one ignoring case), `set-ended`, `set-mismatch` (§8 rule 5), `set-open` (§8 rule 3), `bad-outcome`, `bad-policy`, `bad-results`,
`transition-unknown`, `result-exists`, `supersedes-unknown` (§9b), `bad-dependency` (§9c). A new rule adds a new id and never renames one.
2. **Bulk read.** One `list` call returns every open work order with its state, partners, last outcomes and gaps;
   `list --set <name>` returns that landing set whole, members with their records, and exits 4 if it was never
   named. A member whose work order the store does not hold yet (a set may be named before its members are cut), or
   whose record is torn, is listed with `"record": null`, and the call still exits 0, so the set reads whole and the
   gap is visible. Dan's patrol (Dan 1.x `squash_held.py`, `unanswered_requests.py`, `stalled_work_orders.py`,
   `review_waits.py`), the queue pass and the dirty-folder list at cut, at landing and at lead start each use one
   `list` call, never one process per record.
3. **Single read.** `show <id>` for one record.
4. **Open failures.** `failures` returns every open failed landing (§4 rule 4) in one call.
5. **Missing store.** A read (`show`, `list`, `failures`) given a store folder that does not exist exits 5, names
   the missing store and creates nothing. Only `cut`, the first write, creates the store folder.

Test cases: `list_set_member_without_record_is_null`, `fail_landing_recorded_and_listed_by_failures`, `read_of_missing_store_exits_5_and_creates_nothing`,
`first_cut_creates_store`.

Call volume, as estimated by the Dan designers (not measured): Dan 2.x #9438 gives 3-10 reads and 2-5 transitions per
request, plus one list per queue pass. Dan 1.x #54506 gives a few reads and writes per event across 26 landing
files, and one read per cut at plan-check.

Budget: lead start calls `list` on its critical path, so `list` over a realistic fixture store is a validation
measure. The orchestrator sets its threshold from the Dan 2.x lead-start estimate, and the lib lane writes it in the
validation group. No unit or zone test measures speed. The list latency budget measures performance; it does not gate the native interface.

Test cases: `refused_transition_exits_nonzero_with_rule`, `refused_transition_leaves_record`,
`list_returns_all_open_in_one_call`, `list_includes_partners_outcomes_and_gaps`, `show_unknown_id_refused`,
`join_records_event_without_vcs`.

## 9b. Promotion policy

ccwkolib answers one question: do the results recorded for this work, in this scope, meet what the repository's
policy requires for this transition from this parent? It answers yes or no and names each requirement that is
missing, failed, held or stale. It runs no test, makes no version-control query, and blocks nothing. The caller
decides what to do with the answer. (Bob approved shared promotion policy, creator #673/#674, moot
bf2263f5-ddd2-422b-9e7b-19e89ddd6434; reconciled with Designer-Dan, Designer-Dan2x and Designer-Wuji, creator #728.)

A promotion transition is caller text (for example `zone`, `integration`, `develop-1.0`, `main`), separate from the
§4 lifecycle. No §4 transition reads a policy or a result. So `zone_test_pass`, `push_verified` and `close` behave
exactly as in §4 whatever an evaluation says: an order closes and its folder goes right after its verified zone push
even when every later promotion is blocked, and an ordinary remote checkpoint push is not a promotion and never asks.

### Results

A result is `{id, name, outcome, revision, scope, at, actor, evidence, supersedes}`.

- `id` names the result, in the §3 id form, unique among the order's results. A retry of the identical result is
  accepted as described below; a different valid result with the same id is refused with `result-exists`.
- `name` is the requirement it answers (§3 id form).
- `outcome` is `pass`, `fail` or `held` (anything else is `bad-outcome`). `held` is a result that does not satisfy
  its requirement yet and is not a failure: Dan 2.x's approval given with a fix that is not folded in
  (`approval/verify.py:39-56`). It stops being held only when a later result supersedes it.
- `revision` is the result's validity key: opaque nonblank text the caller builds from whatever the result depends
  on (rule 7). `scope` is opaque nonblank text.
- `at` and `actor` follow §3; `evidence` is the list of outcome references, as on a history entry.
- `supersedes` is optional: the id of an earlier result on the same order with the same name and scope, at any
  revision. An id the order does not hold, or one with another name or scope, is refused with `supersedes-unknown`.
  Supersession is how a caller carries a result to a new revision, revokes it, answers a send-back, or releases a
  hold, explicitly, without relying on clocks.

An authorized agent report (a review, a Kong check) is a result like any other; its `actor` is the agent.

1. `ccwko result <id> --result-id <rid> --name <n> --outcome pass|fail|held --revision <key> --scope <s>
   --at <time> --actor <a> [--evidence <ref>]... [--supersedes <rid>]` appends one result to the `results` list of
   order `<id>` (positional, as in the other ccwko commands). An unknown order exits 4. Results are append-only:
   nothing is replaced or deleted. A record with no `results` key reads as an empty list. Retrying a result already
   recorded on that order succeeds (exit 0) and returns the current order unchanged, without an append or a store
   write, even if the result has since been superseded or the order closed. Equality covers all nine stored fields,
   including the order and duplicates in `evidence` and the optional `supersedes`. A different valid payload with the
   same result id is refused with `result-exists` (exit 3), without a write.
2. Recording a result changes neither state nor history, and is accepted in every state, `closed` and `withdrawn`
   included, because combined tests and reviews run after the order has closed (§4 rule 2).
3. A blank or absent result id, time, actor, name, revision or scope is refused with `evidence-missing`; a time not
   in the §3 form with `bad-time`; a result id or name outside the §3 id form with `bad-id`. Revision and scope have
   no form beyond nonblank. A refused result leaves the record unchanged.

### Policy

The caller passes the repository's policy as JSON. ccwkolib never stores it. Shape:

```json
{"transitions": {"<transition>": {"default": ["<item>", ...], "parents": {"<parent>": ["<item>", ...]}}},
 "reporters": {"<name>": ["<actor>", ...]}}
```

- An item is one requirement name, or names joined by `|` of which any one suffices (Wuji `item_alternatives`).
- For a transition, the item list is `parents[<parent>]` when that key is present, else `default`. Keys match
  exactly: no case folding and no ref-name normalisation (Wuji `publish_for`).
- An empty item list requires nothing. That is the operator's choice.
- `reporters` limits who may answer a name. A result from an actor not listed for its name is not counted. A name
  with no `reporters` entry accepts any actor. A team whose landing tool approves some changes itself (Dan 2.x's
  docs seat, `documents/docs_seat_refusal.py`) lists that tool's actor.
- Unknown or repeated keys, a non-array list, a non-string, empty or blank item, an empty alternative (`a||b`, `|a`,
  `a|`) or an empty parent key are `bad-policy`, with the reason naming the key. `transitions` is required;
  `parents` and `reporters` are optional. The decoder follows Wuji's `decode_evidence_member` exact-keys rule.
  Wuji read a hand-edited `a|` as `a`; here it is refused, since a policy is written new for ccwkolib and Wuji's own
  init never wrote one.
- Every alternative of every item, and every `reporters` key, must be in the §3 id form; otherwise the policy is
  `bad-policy`, with the reason naming the item or key. Nothing is trimmed: `a| b` is refused, since no result name
  can hold a space and the item could never be met.
- A transition the policy does not name is refused with `transition-unknown`. It is never read as "require nothing".

### Evaluation

Input: transition, parent, scope, a default revision, optional revisions per requirement name, the policy, and
results. Results come from the named order's `results` in the store, plus any results the caller passes in the
request (a caller with no store passes them all). Both use the shape above; ids must be unique across both
(`result-exists`), even when duplicate results are identical. The recording retry exception does not apply to
evaluation.

4. For each name, only results with that exact name and scope, from an allowed reporter, count. A counting result
   that another counting result supersedes is set aside. Of the rest, those whose revision equals the evaluated
   revision for that name decide: one decides alone; of several, the latest by `at` (text order, §3) decides, and on
   equal `at`, `fail` before `held` before `pass`. On a full tie (same `at`, same outcome), the first in recording
   order decides and names the result: stored results in the order they were appended, then request results in the
   order given. Supersession is always applied before time, so the end of a
   supersession chain wins over a newer timestamp elsewhere in it (Dan 2.x
   `test_approval_supersedes_newer_timestamp`). When none is left at this revision but some counting result exists
   at another, the name is `stale`. When none counts at all, it is `missing`.
5. An item is satisfied when any of its alternatives is `pass`. An unsatisfied item takes the first status that
   applies to any of its alternatives, in the order `failed`, `held`, `stale`, `missing`, and lists each
   alternative's own status. The words are exact: an alternative's status is `pass`, `fail`, `held`, `stale` or
   `missing`; an item's is `satisfied`, `failed`, `held`, `stale` or `missing`; the `missing`, `failed`, `held` and
   `stale` lists hold the policy text of the unsatisfied items with that item status.
6. `eligible` is true when every item is satisfied, so an empty list is eligible.
7. **The validity key is the caller's.** Revision comparison is exact text, and ccwkolib does not know what the text
   means. The caller builds the key from everything the result depends on, the same way when it records the result
   and when it asks, and may use a different key per requirement (`--revision-of`). A `--revision-of` for a name
   the chosen item list never asks for is ignored, not refused, so one caller can send the same keys to several
   evaluations (rule 9). Keys in use today:
   - Dan 1.x combined zone test of a landing set: the base commit and every partner's tree, in set order
     (`set_g4_stale.py:_evidence_changed` compares the base as a commit and partners as trees), so a base that
     moves to an equal tree, or any partner that moves, makes the result stale.
   - Dan 2.x approval: the commit. Dan carries a verified approval to a new commit explicitly: it checks the move
     itself (`approval/retention.py:33-48`, Wuji `rereview` `same_patch`) and records a new `pass` at the new commit
     that supersedes the old one. No patch identity from Wuji is needed (creator #755).
   - Dan 2.x tool-check: the own-diff hash (`folders/checks.py:carry_tool_check`). Dan 2.x combined tests: the
     integration commit (`publication/gate.py:53-62`).
8. Evaluation reads and never writes. An ineligible answer is exit 0 with `"ok": true` and `"eligible": false`.
   Every caller branches on `eligible`, never on the exit code or `ok`; a caller that treats a successful answer as
   a pass, as Dan treats a Wuji answer today (`adapters/wuji.py:66`), would advance work that is not eligible.
9. One evaluation judges one set of keys. Where a step needs more, the caller makes one evaluation per need and
   combines them:
   - publication of a batch (Wuji SPEC-land 10): the batch tip on the publish transition, and each member on the
     land transition; all must be eligible.
   - a hotfix, or a commit already on the remote, accepted when either of two lists holds: one evaluation per list;
     either eligible suffices.
10. Evaluation ignores the order's lifecycle state. With `--order`, the answer carries the order's `state`, so a
    caller that refuses withdrawn work (Dan 2.x `landing/unapproved.py`) needs no second call.
11. Facts that need a repository stay with the caller, which records the outcome as a result: a commit older than its
    approval or with an unreadable time (Dan 2.x `approval/verify.py:60-67`), a partner missing from the recorded set
    but already in the base (Dan 1.x `missing_partners_stale.py`, `partners_at_base.py`), and an unreadable
    repository. ccwkolib sees only the text it is given.

`ccwko evaluate --transition <t> --parent <p> --revision <r> [--revision-of <name>=<r>]... --scope <s>
--policy <file> [--order <id>] [--results <file>]`. `--results` is a JSON array of results; a malformed one is
`bad-results`. Without `--order` the store is not opened, so `evaluate` works without a store. With `--order`, an
unknown id exits 4 and a missing store exits 5 (§9a rule 5). Answer:

```json
{"ok": true, "eligible": false, "transition": "integration", "parent": "develop-1.0", "scope": "lib",
 "state": "closed",
 "requirements": [
   {"requirement": "zone-test", "status": "satisfied",
    "alternatives": [{"name": "zone-test", "revision": "r2", "status": "pass", "result": "zt-2"}]},
   {"requirement": "combined-test|ccjin-proven", "status": "stale",
    "alternatives": [{"name": "combined-test", "revision": "r2", "status": "stale", "result": null},
                     {"name": "ccjin-proven", "revision": "r2", "status": "missing", "result": null}]}],
 "missing": [], "failed": [], "held": [], "stale": ["combined-test|ccjin-proven"]}
```

`requirements` keeps policy order; each alternative names the revision it was judged at and the id of the deciding
result, or null. `missing`, `failed`, `held` and `stale` list the unsatisfied items by their policy text, in policy
order. `state` is present only with `--order`.

The library provides `decode_policy`, `requirements_for(policy, transition, parent)`, `evaluate(requirements,
reporters, revisions, scope, results)` as pure functions, `record_result` as a work-order change, and
`ledger_result` and `ledger_evaluate` over the store, disabled without store access when off (§2).

### Shared fixtures

One fixture set, `crates/ccwkolib/tests/fixtures/promotion/`, one JSON file per case holding the policy, results,
steps and expected answers. A step may carry its own results, added to those before it, and its own policy, used
for that step only (`held_until_fix_folded`, `docs_approver_listed`). The lib tests and both Dans' adapter tests read
the same files. Every fixture asserts
`ok` and `eligible` separately. Policy used by the cases unless a case says otherwise:

`{"transitions": {"zone": {"default": ["zone-test"]}, "integration": {"default": ["zone-test", "combined-test",
"agent-review"], "parents": {"hotfix": ["zone-test", "agent-review"]}}}, "reporters": {"agent-review": ["adams",
"kong"]}}`

This policy exercises the rules; it is not Dan's (Dan 2.x configures `approval`, the four publish alternatives and
`hotfix-tested`, `model/wuji.py:7`). Scope is `lib` and parent `develop-1.0` unless a row says otherwise. Rows that
use the lifecycle run cut, join, zone-test-pass, push-verified and close before any `result` or `evaluate`; no
transition writes a result, so every result is an explicit `result` step.

| Fixture | Results (id name outcome revision, extra) | Request | Expected |
|---|---|---|---|
| `zone_pass_falls_short_for_integration` | z1 zone-test pass r1 | zone, r1; then integration, r1 | zone eligible; integration ineligible, missing `combined-test`, `agent-review` |
| `ineligible_is_ok_exit_0` | z1 zone-test pass r1 | integration, r1 | exit 0, `ok` true, `eligible` false |
| `stale_revision` | z1 zone-test pass r1 | zone, r2 | ineligible, stale `zone-test` |
| `partner_moved_goes_stale` | c1 combined-test pass `B1 p:T1 q:T2`; z1, a1 passing at the same key | integration, `B1 p:T1 q:T3` | ineligible, stale `zone-test`, `combined-test`, `agent-review` |
| `per_requirement_revision` | z1 zone-test pass r1, c1 combined-test pass `B1 p:T1`, a1 agent-review pass P1 by kong | integration, r1, `--revision-of combined-test=B1 p:T1`, `--revision-of agent-review=P1` | eligible |
| `failed_required_test` | z1 pass r1, c1 combined-test fail r1, a1 agent-review pass r1 by adams | integration, r1 | ineligible, failed `combined-test` |
| `later_pass_after_fail` | c1 combined-test fail r1 at t1, c2 pass r1 at t2, plus z1, a1 passing | integration, r1 | eligible |
| `supersession_beats_timestamp` | a1 agent-review fail r1 by kong at t2; a2 agent-review pass r1 by kong at t1, supersedes a1; z1, c1 passing | integration, r1 | eligible |
| `revoked_by_superseding_fail` | a1 agent-review pass r1 by kong; a2 fail r1 by kong supersedes a1; z1, c1 passing | integration, r1 | ineligible, failed `agent-review` |
| `carried_forward_result` | a1 agent-review pass P1 by kong; a2 pass P2 by kong supersedes a1 | integration on agent-review alone at P2; then at P1 | P2 satisfied; P1 stale |
| `held_until_fix_folded` | a1 agent-review held r1 by kong; z1, c1 passing at r1 and r2 | integration, r1; then a2 pass r2 supersedes a1, integration, r2 | r1 ineligible, held `agent-review`; r2 eligible |
| `different_parent_requirements` | z1 zone-test pass r1, a1 agent-review pass r1 by kong | integration, r1, parent `develop-1.0`; then parent `hotfix` | develop-1.0 ineligible, missing `combined-test`; hotfix eligible |
| `unauthorized_agent_report` | a1 agent-review pass r1 by bilby, z1, c1 passing | integration, r1 | ineligible, missing `agent-review` |
| `other_scope_ignored` | z1 zone-test pass r1 in scope `docs` | zone, r1 | ineligible, missing `zone-test` |
| `alternative_satisfies` | policy integration default `zone-test`, `combined-test\|ccjin-proven`, `agent-review`; z1 zone-test, j1 ccjin-proven, a1 agent-review by adams, all pass r1 | integration, r1 | eligible |
| `batch_tip_and_members` | policy `land: [agent-review]`, `publish: [combined-test]`; c1 combined-test pass T at the tip; a1 agent-review pass M1 by kong; none at M2 | publish, T; land, M1; land, M2 | eligible, eligible, ineligible stale `agent-review` (a1 at M1 counts, as in `stale_revision`): the batch does not publish |
| `either_list_hotfix` | policy `publish: [combined-test]`, `hotfix: [hotfix-tested]`; h1 hotfix-tested pass r1 | publish, r1; hotfix, r1 | publish ineligible, hotfix eligible: either suffices |
| `equal_time_fail_wins` | c1 combined-test pass r1 at t1, c2 combined-test fail r1 at t1, neither superseding; z1, a1 passing | integration, r1 | ineligible, failed `combined-test` |
| `fail_at_current_after_old_pass` | c2 combined-test fail r2 at t1, c1 combined-test pass r1 at t2; z1, a1 passing at r1 and r2 | integration, r2 | ineligible, failed `combined-test` (the r1 pass is later but at another revision, so the r2 fail decides) |
| `docs_approver_listed` | policy reporters `agent-review: [adams, kong, codeteam-land]`; a1 agent-review pass r1 by codeteam-land; z1, c1 passing | integration, r1; then the fixture policy, same results | eligible; then ineligible, missing `agent-review` |
| `withdrawn_order_still_evaluates` | z1 zone-test pass r1; the order withdrawn | zone, r1, `--order` | eligible, `state` `withdrawn` |
| `unknown_transition_refused` | any | `release` | exit 3, `transition-unknown` |
| `bad_policy_refused` | policy with an extra key | any | exit 3, `bad-policy` |
| `checkpoint_push_needs_no_policy` | none | the lifecycle rows only, on an order whose every promotion is ineligible | each exits 0; no evaluation is made |
| `close_and_cleanup_while_promotion_blocked` | z1 zone-test pass r1, recorded after close | the lifecycle with close `removed`; then evaluate integration, r1 | closed with folder removed; integration ineligible |
| `result_on_closed_order` | c1 combined-test pass r1, recorded after close | the lifecycle, then the result | exit 0, state stays `closed`, history unchanged |

Test cases: each fixture by name, plus `result_appended_not_replaced`, `result_changes_no_state`,
`result_bad_outcome_refused`, `result_id_clash_refused`, `supersedes_unknown_refused`,
`supersedes_other_name_refused`, `evaluate_without_order_opens_no_store`, `evaluate_unknown_order_exits_4`,
`empty_list_is_eligible`, `policy_keys_exact_match`, `evaluate_disabled_touches_no_store`.

Sources: Wuji 01f8fbd52 (`crates/land/src/evidence/{decode_evidence_member,publish_for,evidence_rule}.rs` and their
tests, `crates/land/tests/publish_zit/publish_branches.rs`; paused, untested, read as reference only, nothing
copied that reads git); Wuji b84b9e75b `crates/land/src/evidence/{missing_names,decode_evidence_rule,
missing_evidence}.rs`, `crates/wuji-types/src/land/evidence/{missing_items,item_alternatives}.rs` with their tests,
and `docs/spec/SPEC-land/10-evidence.md`; Dan 1.x b81b4abc4 `lib/dan/landing/approval/{set_g4_stale,
missing_partners_stale}.py` and `folders/partners_at_base.py` (Designer-Dan: nothing at that commit tests them
directly, so these fixtures are their first tests); Dan 1.x a11064a94 and Dan 2.x 045a36c79
`lib/dan/landing/records/evidence.py`; Dan 2.x 045a36c79 `landing/approval/{verify,retention}.py`,
`landing/landing/unapproved.py`, `publication/gate.py`, `folders/checks.py` and Designer-Dan2x's inventory of every
approval, publish and promote judgment (creator #728). Dan's `wujiflow/moves.py::_stale` decides only that a squash
made on an old base is squashed again; it is not result staleness and is not a source.

Kept from the sources: an item holds by any one of its names and a list needs every item, unmet items in rule order
as written; a missing rule refuses and never means "none", while an empty list is the operator's "none"; results bind
to the key the caller observed; the chain end of an approval wins over timestamps.

Changed on purpose: Wuji and Dan record evidence only when it holds, once per name and commit, so a failure leaves
nothing. Here a result carries `pass`, `fail` or `held`, may be recorded again, and may supersede an earlier one, so a
failed required test is named `failed`, a held approval `held`, and a revoked approval is a superseding `fail` rather
than a deleted file. On equal times with no supersession, `fail` wins; Dan 2.x accepts this in place of its `>=`
(`unapproved.py:63`, `verify.py:111`) and records an answer to a send-back as a result superseding it (creator
#755). A malformed alternative is refused, as creator #755 confirms. Shared cases for carried approval
(`carried_forward_result`), rework revocation (`revoked_by_superseding_fail`), a listed docs approver
(`docs_approver_listed`), a combined failure then a pass at the same tip (`later_pass_after_fail`), a current failure
after an old pass (`fail_at_current_after_old_pass`) and an equal-time failure (`equal_time_fail_wins`) are the ones
Dan 2.x asked for. Dan 1.x calls a last combined run that did not pass `stale` (needs a rerun); here it is `failed`.
Both are ineligible. Wuji's own name rule (lowercase, digits and `-`, 1-40) is narrower than the §3 id form; every
Dan and Wuji evidence name fits both.

## 9c. Feature children, dependencies and cleanup

A feature is an ordinary parent work order and its direct children, linked by `parent` (§3). Membership does not create a landing set, reserve a group, make siblings partners, or gate lifecycle transitions. A child may close independently. For example, with A → B → D and independent C, C may close alone; closing A satisfies B's edge but not D's edge to B. Promotion policy (§9b) remains separate: Dan supplies validity keys for the actual affected inputs, including relevant producer revisions, both when recording and evaluating results. The library does not inspect repositories, run work or retry cleanup.

Cut P normally, then cut a child with `ccwko cut B --parent P --group Z --goal <goal> --done-when <done> --at <time> --actor <actor> [--depends-on A]...`. Each dependency names a distinct existing direct child of P, directed from producer A to consumer B. Dependency-bearing cuts require an existing parent and reject a missing or foreign producer, self-reference or duplicates as `bad-dependency` without a write. Malformed ids are `bad-id` where checked. A parent-only cut retains the existing parent-link behaviour without a new parent lookup. Existing records without `dependencies` read as an empty list.

A recut may name both `attempt_of` and dependencies. For a correction of a feature part, the caller supplies `--attempt-of` for the immediate predecessor, the same group and feature parent, and the explicit dependencies; these links are not synthesized. Test `ledger_cut_inherits_from_a_predecessor_beside_or_as_the_producer` covers a joined, closed predecessor distinct from the producer and one that is also the producer: both preserve the dependency and inherit the predecessor's partners under §4, with one new record written and existing records unchanged.

A dependency discovered after cut is recorded with `ccwko add-dependency B --depends-on A --at <time> --actor <actor> [--evidence <ref>]...`, or Rust `ledger_add_dependency`. Under the store hold it appends the edge and a reported history entry without recutting or changing the consumer's state, partners or prior results. New edges are accepted in `cut`, `joined`, `zone_tested` and `pushed`. A valid retry of an existing edge succeeds unchanged, including after the consumer ends; a new edge on `closed` or `withdrawn` is `transition-not-allowed`. A missing consumer is not found; an invalid sibling or direct or transitive cycle is `bad-dependency`. A refusal writes nothing.

`ccwko feature P --json` returns `{"ok":true,"parent":"P","children":[{"id":"B","group":"Z","state":"cut","attempt_of":null,"dependencies":["A"],"unmet_dependencies":["A"],"cleanup_pending":false}],"parent_ready":false}`. Rust exposes `feature_status` over supplied records and `ledger_feature` over the store. Each child's `attempt_of` is its immediate predecessor id or null; it does not change readiness. Children and dependency ids are sorted; only direct children appear, including withdrawn children. A direct dependency is unmet until its producer is `closed`; withdrawal does not satisfy it. `parent_ready` is true only when there is at least one non-withdrawn direct child and every non-withdrawn child is closed with no unmet dependencies. The parent's own state does not count. No children or only withdrawn children yields false. A successful false answer exits 0; callers must inspect `parent_ready`. An absent parent exits 4 and a store fault exits 5.

Feature reads use a strict scan: a torn or vanished record or another scan error is a store fault, not an incomplete readiness answer. This differs from the permissive bulk list in §5. The ledger's dependency addition and cleanup-pending query also use strict scans.

A `close` with `--clean-failed <error>` still closes the order (§4) and leaves a cleanup obligation, without preventing readiness. `ccwko cleanup-pending --json` reports `{"ok":true,"pending":[{"id":"B","group":"Z","error":"..."}]}` across orders; Rust exposes `cleanup_pending` and `ledger_cleanup_pending`. After the caller resolves cleanup, `ccwko cleanup-resolved B --at <time> --actor <actor> [--evidence <ref>]...` or `ledger_cleanup_resolved` records the resolution once. It preserves the original failure in history; a repeat resolution with a valid report is unchanged, as is a repeated close, and neither silently clears an unresolved failure. Cleanup resolution does not change readiness or the order's state. The caller owns cleanup and retries.

## 9d. Numbered correction decisions

`ccwko correction --input FILE --json` reads a caller-supplied JSON request and returns a decision without opening a work-order store; `--store` is not accepted. Rust callers can use `correction::decode_correction` and `correction::decide_correction`. The library does not persist rejection history, create a work order or checkout, invoke a VCS or agent, send mail, or dispatch a correction. Dan owns the history and acts on the decision.

```json
{"root":"0001343-b","submission_id":"s1","attempt_of":null,"revision":"r1","threshold":4,"history":[]}
```

The request has exactly `root`, `submission_id`, `attempt_of`, `revision`, `threshold` and `history`. `root`, `submission_id` and `revision` are nonblank strings; `attempt_of` is a string or null, supplied as context rather than used for numbering. `threshold` is a positive unsigned integer. The history array is ordered for the original part; each object has `submission_id`, `revision`, `evidence`, `at`, and optionally `number` and `disposition`. Its submission id and revision are nonblank strings, `at` is a string, and `evidence` can be any JSON value. If saved, `number` is an unsigned integer and `disposition` is `issue` or `refer`; both must appear together. Unknown or repeated keys, missing required fields and incorrect types are refused.

Number distinct submissions in the order of their first appearance in history, counting repeated entries once. A current submission absent from history takes the next ordinal; one present without a saved decision keeps its existing ordinal. An id associated with conflicting revisions, a saved number different from its ordinal, conflicting saved dispositions, or an incomplete saved pair is refused. When the current submission has a saved number and disposition, return them unchanged with `replay: true`, even when the positive threshold has changed. Otherwise `replay` is false and disposition is `refer` when the number is at least the threshold, `issue` otherwise. Dan supplies the threshold (its proposed default is 4).

The successor is a proposal, formed by appending `-` and the number with at least two digits to the supplied root; no suffix is parsed. Thus root `0001343-b-07` yields `0001343-b-07-01` for the first submission. A successful example is `{"ok":true,"number":1,"successor":"0001343-b-01","disposition":"issue","replay":false}`. Malformed or incoherent input and input-file errors return a usage error and exit 2; success exits 0. The result does not itself issue or refer a correction.

## 10. Provenance

Every ported test names its source repository, path and commit in a provenance table beside the tests, not in code
comments. Sources: Wuji f881eadc5 and d0152587d; Dan 1.x 91d8e7e9b; Dan 2.x 70f2c0d94. Nothing is copied for join
exit 6, manual folder removal, Jin 1 receipts, the v5.4 lane and exchange, git backups or jj paths.

## 11. Open

| Item | Owner | Status |
|---|---|---|
| `list` validation threshold at lead start | Orchestrator | set when the `ccwko list` order is cut |
| Concurrency across processes and machines | Designer | next |
| Who owns the record files at cutover | Bob, with Dan's designers | not before the first slice lands |
| Whether Wuji reports scope through Dan or directly | Designer with Wuji | open |
| Dan 2.x queue and findings conditions | Designer | being read; Dan policy unless shown otherwise |