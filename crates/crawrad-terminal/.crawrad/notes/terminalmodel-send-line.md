---
id: terminalmodel-send-line
kind: doc
target_file: src/lib.rs
line_hint: 83
author: 
created: 
title: "TerminalModel::send_line"
tags: []
signature: "pub fn send_line (& self , command : & str)"
---

Types a line into the active tab's shell (#168).

Nothing happens on a tab without one: the Welcome page is not a shell and
must not pretend to accept input.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
