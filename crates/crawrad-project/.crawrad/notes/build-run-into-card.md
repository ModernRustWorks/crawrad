---
id: build-run-into-card
kind: doc
target_file: src/build_run.rs
line_hint: 26
author: 
created: 
title: "into_card"
tags: []
signature: "pub fn into_card (call : CargoCall , reporter : Reporter < Outcome > , gate : TargetGate)"
---

Runs a cargo call into the Run card, and answers the task (#158).

The target the call names is installed first when this machine does not
have it, and the card says so while rustup works, because that step is
tens of megabytes.

# Examples

```rust
// It spawns cargo, so the proof is in `src/test/build_run/test.rs`,
// which drives a real task with a stubbed target gate.
```
