---
id: pty-liveterminal-start-select
kind: doc
target_file: src/pty.rs
line_hint: 269
author: 
created: 
title: "LiveTerminal::start_select"
tags: []
signature: "pub fn start_select (& mut self , line : i32 , column : usize , grab : Grab)"
---

**Starts a selection** at one cell, one gesture's worth (#200).

`line` is the grid's own numbering: 0 is the top of the screen and a
NEGATIVE line is scrollback, which is how the whole crate addresses
what scrolled off. `column` is zero-based.

A second call starts over. A panel where the person clicks somewhere
else must not grow the old selection to meet the new click.

# Examples

```rust,no_run
// A real shell is needed; the gates are in `src/test/pty/test.rs`.
use crawrad_terminal::pty::{Grab, GridSize, LiveTerminal};
use crawrad_terminal::session::ShellType;

let mut term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default())
    .expect("the shell starts");
term.start_select(0, 0, Grab::Lines);
println!("{:?}", term.selected());
```
