---
version: v0.1
---

# Feature children and directed dependencies

Status: built in vwqkzywkrnluqvszlvztzpwnrorrppku

## Context

A feature needs child requests to progress independently while exposing actual producer dependencies and delivery readiness. Landing sets reserve a group and require their members' partner groups; using one for feature membership would couple unrelated siblings. A failed cleanup must remain visible even though the work order closes after its verified push.

## Decision

Use ordinary parent links for feature membership and explicit directed sibling dependencies for the work that actually depends on other work. Report readiness from direct children's recorded states and unmet edges, without creating a set, reserving a group or adding lifecycle gates. Withdrawn children remain visible but do not count toward readiness, and a withdrawn producer does not satisfy an edge. Record later-discovered edges without recutting the consumer.

Keep failed cleanup visible until an idempotent reported resolution, preserving the failure in history. Cleanup does not gate feature readiness. Promotion evaluation remains separate: the caller supplies validity keys for affected inputs, including relevant producer revisions, and owns execution and cleanup retries. The library makes no repository or backend calls for these decisions.

The detailed contract is in [SPEC §9c](../../SPEC.md#9c-feature-children-dependencies-and-cleanup). Authority: Designer's feature graph decision `2b252aee`, superseding `ffd4eb2a`, and confirmations #921 and #943.
