---
id: source-control-question
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::question"
tags: []
signature: "pub fn question (& self) -> Option < String >"
---

The question the panel shows while a Discard waits.

It names the file when there is one and counts them when there are
more, and it says what cannot be undone -- nothing anywhere holds a
copy of what this throws away.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
