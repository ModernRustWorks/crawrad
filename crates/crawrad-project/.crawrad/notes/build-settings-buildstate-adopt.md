---
id: build-settings-buildstate-adopt
kind: doc
target_file: src/build_settings.rs
line_hint: 287
author: 
created: 
title: "adopt"
tags: []
signature: "pub fn adopt (& mut self , m : BuildMode , card : BuildProgress)"
---

Puts a Run card in the slot for a mode, making the slot if there is none.

For a card written somewhere else: a browser Run owns its own and the
window adopts whatever it says now (#159), where a desktop Run is fed line
by line.

# Examples

```rust
use crawrad_project::build_progress::BuildProgress;
use crawrad_project::build_settings::{BuildMode, BuildState};

let mut state = BuildState::default();
state.adopt(BuildMode::Run, BuildProgress::new("Running", "demo", "cargo build"));
assert!(state.run(BuildMode::Run).is_some());
```
