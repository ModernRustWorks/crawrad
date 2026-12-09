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
panel started, and not merely the shell sitting behind it.

**On Windows the byte alone is not enough, and that was measured, not
assumed.** The pseudo-console does raise the event, but a Windows process
can have Ctrl+C ignored and **the flag is inherited by every child it
creates** -- so every process in the pty ignored it. A `ping -n 30` kept
printing for the full thirty seconds, and the command typed after the
interrupt only ran when the ping ended on its own. `LiveTerminal::start`
therefore clears the flag before the shell exists, through
`crawrad_os::console::let_ctrl_c_reach_children`. After that the same
measurement showed the replies stop dead: two before the byte, two six
seconds later.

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
