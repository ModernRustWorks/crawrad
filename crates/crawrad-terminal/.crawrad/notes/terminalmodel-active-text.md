---
id: terminalmodel-active-text
kind: doc
target_file: src/lib.rs
line_hint: 94
author: 
created: 
title: "TerminalModel::active_text"
tags: []
signature: "pub fn active_text (& self) -> Option < String >"
---

What the active tab's screen shows right now (#168).

`None` on a tab with no shell, so the panel can tell an empty terminal
from no terminal at all.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
