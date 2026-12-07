---
id: build-settings-buildstate-ensure-default-targets-for
kind: doc
target_file: src/build_settings.rs
line_hint: 730
author: 
created: 
title: "BuildState::ensure_default_targets_for"
tags: []
signature: "pub fn ensure_default_targets_for (& mut self , member : Option < & std :: path :: Path >)"
---

The targets the Build dialog opens on, for a given project (#182).

A project that builds for one platform is unchanged: the host machine. A
project that builds for more than one opens on the platform it last ran for,
so Build and Run never disagree about where the program goes.

A selection that already belongs to that platform is left alone: ticking
another desktop target is an answer, not an accident.

# Examples

```rust
use crawrad_project::build_settings::BuildState;

// With no project to ask about, the host rule is unchanged.
let mut state = BuildState::default();
state.ensure_default_targets_for(None);
assert!(!state.selected_targets.is_empty());
```
