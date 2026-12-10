---
id: pty-liveterminal-extend-select
kind: doc
target_file: src/pty.rs
line_hint: 279
author: 
created: 
title: "LiveTerminal::extend_select"
tags: []
signature: "pub fn extend_select (& mut self , line : i32 , column : usize)"
---

Drags the selection **out to another cell**.

Nothing happens when nothing was started, which is not a failure: a
panel reports mouse movement whether or not a button is down.

The kind is kept from [`Self::start_select`], so a double click that
turns into a drag keeps taking whole words -- the behaviour every
terminal has and nobody writes down.

# Examples

```rust,no_run
# use crawrad_terminal::pty::{Grab, GridSize, LiveTerminal};
# use crawrad_terminal::session::ShellType;
# let mut term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default()).unwrap();
term.start_select(0, 0, Grab::Cells);
term.extend_select(0, 5);
```
