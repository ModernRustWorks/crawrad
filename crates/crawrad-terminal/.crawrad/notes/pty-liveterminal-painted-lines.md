---
id: pty-liveterminal-painted-lines
kind: doc
target_file: src/pty.rs
line_hint: 231
author: 
created: 
title: "LiveTerminal::painted_lines"
tags: []
signature: "pub fn painted_lines (& self) -> Vec < Vec < crate :: paint :: Run > >"
---

**The visible grid in COLOUR**, one row of runs per line (#200).

The same rows [`Self::lines`] gives, with what that one drops: the
foreground, the background and the attributes of every cell, gathered
into stretches drawn one way. [`crate::paint`] is where the reading
lives; this is only the lock and the rows.

A panel drawing this instead of `lines` is the difference between
reading a `cargo` build and squinting at one.

# Examples

```rust,no_run
// A real shell is needed, so this one is not run here; the gates are
// in `src/test/pty/test.rs` and `src/test/paint/test.rs`.
use crawrad_terminal::pty::{GridSize, LiveTerminal};
use crawrad_terminal::session::ShellType;

let term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default())
    .expect("the shell starts");
for row in term.painted_lines() {
    for run in row {
        println!("{:?} {}", run.style.ink, run.text);
    }
}
```
