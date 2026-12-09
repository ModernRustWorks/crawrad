---
id: pty-live-terminal-interrupt
kind: doc
target_file: src/pty.rs
line_hint: 137
author: 
created: 
title: "LiveTerminal::interrupt"
tags: []
signature: "pub fn interrupt (& self)"
---

Stops what is running, as Ctrl+C does at a terminal.

One byte, `ETX` (`0x03`). It is not a message to the shell and not a command
it could refuse: the pty's own line discipline reads that byte and signals
the **foreground process group**. That is why it reaches a `cargo run` the
panel started, and not merely the shell sitting behind it. On Windows the
console host does the same translation for its pseudo-console.

This is the first thing #200 asks for, and the reason it is first is written
in the issue: *a panel that starts what it cannot stop is a defect, not a
missing feature.*

What it is NOT: a way to stop a program that ignores the signal, and not a
kill. A program that traps `SIGINT` and keeps going keeps going here too,
exactly as it would in any other terminal.

# Examples

```rust
// Proved against a real shell in a real pty, on every platform the suite
// runs on, in `src/test/pty/test.rs`.
```
