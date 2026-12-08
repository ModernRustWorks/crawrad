---
id: source-control-blocked-now
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::blocked"
tags: []
signature: "pub fn blocked (& self) -> Option < Blocked >"
---

Why Commit cannot be pressed, or nothing when it can.

Conflicts are read before anything else because git itself refuses to
commit while a merge is unfinished: the panel must say the same thing
git would, before the person presses anything.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
