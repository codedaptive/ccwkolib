# Promotion policy fixtures

These fixtures sit outside `cases/` and have their own shape, based on ccwko's command flags. Their source is `SPEC §9b`. Each JSON file is an independently readable fixture; a driver executes its steps in order.

## File keys

| Key | Meaning |
|---|---|
| `name` | Filename without `.json` |
| `spec` | `SPEC §9b` |
| `policy` | Policy object passed to evaluate unless a step replaces it; present but unused in `checkpoint_push_needs_no_policy` and `result_on_closed_order`, which have no evaluate step |
| `results` | Results supplied to evaluations, empty for order rows |
| `request` | Ordered array of steps, each identified by `operation` |
| `expected` | One expected entry per step, in the same order |

Result objects use `id`, `name`, `outcome`, `revision`, `scope`, `at`, `actor`, and `evidence`, in that order. Add `supersedes` only when the result supersedes another; otherwise omit it.

## Fixed values

The default policy is:

```json
{
  "transitions": {
    "zone": {"default": ["zone-test"]},
    "integration": {
      "default": ["zone-test", "combined-test", "agent-review"],
      "parents": {"hotfix": ["zone-test", "agent-review"]}
    }
  },
  "reporters": {"agent-review": ["adams", "kong"]}
}
```

Unless a row says otherwise, the parent is `develop-1.0`, scope is `lib`, and revision is `r1`. The order has id `wo-promo`, group `lib`, goal `promotion fixture`, and `done_when` `every step answers as expected`. Its actor is `dan`; cut, join, zone-test-pass, push-verified and close use `2026-12-26T09:00:00Z` through `2026-12-26T09:04:00Z` at one-minute intervals. Withdraw uses `2026-12-26T09:01:00Z`. Lifecycle revisions, including pushed and remote, are `r1`.

Results use `2026-12-26T10:00:00Z` (t1) unless a row specifies `2026-12-26T11:00:00Z` (t2). Evidence is `["fixture-evidence"]`; the actor is `dan` for zone-test, combined-test, ccjin-proven and hotfix-tested, and the named agent for agent-review (adams if only a passing review is specified).

## Steps and expected entries

The step key is `operation`. Lifecycle steps use `id: "wo-promo"` and ccwko flag names. `cut` supplies `group`, `goal`, `done_when`, `at`, and `actor`; `join` supplies `revision`, `at`, and `actor`; `zone-test-pass` supplies `revision`, `outcome`, `at`, and `actor`; `push-verified` supplies `pushed`, `remote`, `at`, and `actor`; `close` supplies `removal`, `at`, and `actor`; `withdraw` supplies `reason`, `at`, and `actor`. The zone-test-pass `"outcome": "passed"` is ccwko's `--outcome` flag, not a §9b result.

A flat `result` step follows ccwko result's interim flags (Orc #746): `result_id` stands for the result's id; the designer's own spelling comes later. It supplies `name`, `outcome`, `revision`, `scope`, `at`, `actor`, and `evidence`, with `supersedes` only when needed. An `evaluate` step supplies `transition`, `parent`, `revision`, and `scope`, and may supply `revision_of`, `order`, step-level `results`, or step-level `policy`. Step-level results are added after the file results for that step only. A step-level policy replaces the file policy for that step only, as in `docs_approver_listed`.

Lifecycle and result expected entries contain `exit_code`, `ok`, resulting `state`, and `history_entries`, the count of history entries after the step. Close also reports its `removal` outcome. Result steps leave state and history unchanged; `result_on_closed_order` demonstrates this. Refusals contain `exit_code`, `ok: false`, and `rule`; bad-policy also contains `reason_contains`.

Evaluate expected entries contain `exit_code` and an `answer` with `ok`, `eligible`, `transition`, `parent`, `scope`, optional `state` when an order is supplied, `requirements`, `missing`, `failed`, `held`, and `stale`. There is no top-level revision in the answer. Each requirement contains `requirement`, `status`, and `alternatives`; each alternative contains `name`, `revision`, `status`, and `result`. The alternative revision is its `revision_of` value when given, otherwise the step revision. The result is the deciding id for pass, fail or held, and null for stale or missing. Alternative statuses are `pass`, `fail`, `held`, `stale`, and `missing`; item statuses are `satisfied`, `failed`, `held`, `stale`, and `missing`. The four lists contain unsatisfied item policy text in policy order, including empty lists.

Rows without an order pass file `results` plus any step-level results as `--results`, with no `--order`. `withdrawn_order_still_evaluates` and `close_and_cleanup_while_promotion_blocked` record results by result steps and evaluate with `--order wo-promo`. `checkpoint_push_needs_no_policy` and `result_on_closed_order` also use an order but do not evaluate. Operation names new beside `cases/` are `zone-test-pass`, `push-verified`, `withdraw`, `result`, and `evaluate`.

`carried_forward_result` uses agent-review alone for the integration default. `alternative_satisfies` replaces combined-test with `combined-test|ccjin-proven`. The batch and hotfix fixtures use their listed transition policies. These keep the default reporters. `docs_approver_listed`'s file policy lists `agent-review: [adams, kong, codeteam-land]`, and its second step replaces it with the default policy. In `batch_tip_and_members`, the land M2 answer is stale under §9b rule 4, even though the spec table says missing.

## Fixtures

| Row | Fixture | What it shows |
|---|---|---|
| 1 | `zone_pass_falls_short_for_integration` | A zone pass leaves combined test and review missing for integration. |
| 2 | `ineligible_is_ok_exit_0` | Ineligibility is a successful evaluation with exit 0. |
| 3 | `stale_revision` | A result for another revision is stale. |
| 4 | `partner_moved_goes_stale` | A changed partner revision makes all results stale. |
| 5 | `per_requirement_revision` | Requirements can each use their own revision key. |
| 6 | `failed_required_test` | A failed combined test blocks integration. |
| 7 | `later_pass_after_fail` | A later pass decides over an earlier failure. |
| 8 | `supersession_beats_timestamp` | Explicit supersession wins over timestamp order. |
| 9 | `revoked_by_superseding_fail` | A superseding failure revokes a pass. |
| 10 | `carried_forward_result` | Supersession carries a review forward and makes the earlier revision stale. |
| 11 | `held_until_fix_folded` | A held review blocks until a superseding result is supplied for the fix. |
| 12 | `different_parent_requirements` | The hotfix parent selects its own requirements. |
| 13 | `unauthorized_agent_report` | An unauthorized agent's review does not count. |
| 14 | `other_scope_ignored` | A result for another scope does not count. |
| 15 | `alternative_satisfies` | ccjin-proven satisfies an alternative requirement. |
| 16 | `batch_tip_and_members` | Publish uses the batch tip and land uses the member revision. |
| 17 | `either_list_hotfix` | Publish and hotfix have distinct requirement lists. |
| 18 | `equal_time_fail_wins` | A failure wins over a pass at the same time. |
| 19 | `fail_at_current_after_old_pass` | A current failure is not satisfied by an older revision's pass. |
| 20 | `docs_approver_listed` | A listed docs approver counts only under the policy that authorizes it. |
| 21 | `withdrawn_order_still_evaluates` | A withdrawn order can still record a result and be evaluated. |
| 22 | `unknown_transition_refused` | An unknown transition is refused. |
| 23 | `bad_policy_refused` | A policy with an extra top-level key is refused. |
| 24 | `checkpoint_push_needs_no_policy` | A checkpoint push does not require promotion evaluation. |
| 25 | `close_and_cleanup_while_promotion_blocked` | Close and removal succeed even when integration is ineligible. |
| 26 | `result_on_closed_order` | Recording a result on a closed order leaves state and history unchanged. |
