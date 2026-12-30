---
version: v0.1
---

# Native Python work-order bindings

Status: built in 5f0eeef7971a89b90b8697c7a23f56a090fec1cd

## Context

Dan needs in-process access to work-order answers without another implementation of policy or storage. The JSON CLI remains useful independently for agents, diagnostics and scripts. Rust consumers must retain the ability to compile ccwkolib out or leave it off by default.

## Decision

Provide a private, optional PyO3 native module that calls the public Rust library directly. Its initial surface covers open orders, result recording, policy evaluation, close, pending cleanup and cleanup resolution; it does not execute cleanup. Return native Python values and typed errors rather than parsing CLI output or retrying through the CLI. The CLI remains independent and unchanged. The list latency budget measures performance and does not gate the native interface. See [SPEC §9a](../../SPEC.md#9a-language-and-interface) for signatures and error contracts, [§2](../../SPEC.md#2-optional-use-dark-by-default) for optional Rust use and the [README](../../README.md#use-the-native-python-module) for offline local wheel use. Authority: Designer decisions `068e918d-b850-4c89-9310-d87a00221508` and `958ec705-4c3e-41e5-ab6f-5a92deed4411`.
