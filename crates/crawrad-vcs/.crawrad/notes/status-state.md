---
id: status-state
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "State"
tags: []
signature: "pub enum State"
---

What happened to one side of a file: the index, or the working tree (#153).

`Untracked` and `Ignored` are neither, strictly -- git reports them on
lines of their own. They are here because the panel shows them in the
same list.

# Examples

```rust
use crawrad_vcs::status::State;

assert_eq!(State::Modified.letter(), "M");
```
