---
id: pty-live-terminal-lines
kind: doc
target_file: src/pty.rs
line_hint: 140
author: 
created: 
title: "LiveTerminal::lines"
tags: []
signature: "pub fn lines (& self) -> Vec < String >"
---

The visible grid, one string per line (#168).

Trailing blanks are taken off: a panel that draws 120 spaces per line
draws nothing and scrolls forever.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
