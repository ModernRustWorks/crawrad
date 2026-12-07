---
id: pty-live-terminal
kind: doc
target_file: src/pty.rs
line_hint: 75
author: 
created: 
title: "LiveTerminal"
tags: []
signature: "pub struct LiveTerminal"
---

A shell living in a pseudo-terminal (#168).

Dropping it closes the pty, which ends the shell: a panel that forgets a
tab must not leave a process behind.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
