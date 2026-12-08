---
id: source-control-commitway-warning
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "CommitWay::warning"
tags: []
signature: "pub fn warning (self) -> Option < & 'static str >"
---

What the panel warns before doing it, when it has to warn.

Amending rewrites history: the last commit's hash changes, and a commit
already pushed comes back as a conflict for whoever pulled it. That is
not something a person should learn afterwards.

# Examples

```rust
// Shown beside the menu row in the panel.
```
