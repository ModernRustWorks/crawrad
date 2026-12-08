---
id: source-control
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl"
tags: []
signature: "pub struct SourceControl"
---

The source control panel's whole state (#153).

It owns the three lists, the collapse state, the commit message and the
selection. The shell draws what `lines` returns and calls `act` and
`commit`; it decides nothing about git.

Reading and writing both go through `crawrad-vcs`, which runs the
person's own git. Nothing here parses git output.

# Examples

```rust
// Driven in `src/test/source_control/test.rs`, against real repositories.
```
