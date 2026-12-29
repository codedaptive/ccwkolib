---
version: v0.1
---

# Numbered corrections and result recording retries

Status: built in yywsxtrqxqnszpnruqzouvmtlnvozwzk; result replay built in rqtnlzxzmqyuttqqmrqnvlownmkxqtwm

## Context

An integration rejection needs a successor for the affected original part without counting multiple findings, duplicate delivery or unrelated recuts as separate rejections. Dan retains the rejection history and controls dispatch; ccwkolib must not reopen a retired folder or run the correction workflow. A lost response to a promotion-result recording also needs a safe retry without duplicating evidence or changing the order.

## Decision

Calculate a numbered correction and referral disposition from caller-supplied, ordered rejection history and a positive threshold, without a store or external calls. Preserve a saved decision on replay, and use the supplied root rather than interpreting a suffix. Dan owns persistence, policy and action; a successor is only a proposal. For a feature part, report the immediate predecessor and reuse the existing cut with caller-supplied parent and dependencies. The detailed contract is in [SPEC §9d](../../SPEC.md#9d-numbered-correction-decisions) and [§9c](../../SPEC.md#9c-feature-children-dependencies-and-cleanup).

Accept an exact same-order promotion-result retry unchanged and without a write, even after closure or supersession. Compare all nine stored fields, including ordered evidence and optional supersedes; refuse a different valid result with the same id. This exception is confined to recording: evaluation still refuses duplicate result ids. See [SPEC §9b](../../SPEC.md#9b-promotion-policy). Authority: Designer amendment `387a1598` and disposition `800d15a6`; correction amendment `a1b9ee71`, Designer #1028 and creator authorization #1020/#1021.
