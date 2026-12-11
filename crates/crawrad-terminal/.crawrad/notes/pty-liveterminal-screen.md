---
id: pty-liveterminal-screen
kind: doc
target_file: src/pty.rs
line_hint: 280
author: 
created: 
title: "screen"
tags: []
signature: "pub fn screen (& self , above : usize) -> crawrad_term_screen :: TermScreen"
---

The screen `above` lines up the history, read in one lock.

`above` is clamped to the history, so a view can ask for "further up"
without knowing how far up there is. The cursor is moved down with the
view, and is `None` once it scrolls out of sight -- or while the program
hides it, as a full-screen program does.

# Examples

```no_run
use crawrad_terminal::pty::{GridSize, LiveTerminal};
use crawrad_terminal::session::ShellType;
let live = LiveTerminal::start(ShellType::Cmd, ".", GridSize { columns: 80, lines: 24 }).unwrap();
let now = live.screen(0);
assert_eq!(now.rows.len(), 24);
```
