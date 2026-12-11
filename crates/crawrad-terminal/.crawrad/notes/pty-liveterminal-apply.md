---
id: pty-liveterminal-apply
kind: doc
target_file: src/pty.rs
line_hint: 330
author: 
created: 
title: "apply"
tags: []
signature: "pub fn apply (& mut self , gesture : crawrad_term_screen :: TermGesture) -> Option < String >"
---

Carries out a gesture on the screen; a copy answers its text.

The gesture carries the grid's line: negative is history.

The view hands over the grid's line, so a press on history selects it. Typing
clears the selection, as every terminal does, and so does a copy.

# Examples

```no_run
use crawrad_term_screen::TermGesture;
use crawrad_terminal::pty::{GridSize, LiveTerminal};
use crawrad_terminal::session::ShellType;
let mut live = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default()).unwrap();
live.apply(TermGesture::Select { line: 0, column: 0, clicks: 3, block: false });
let copied = live.apply(TermGesture::Copy);
assert!(copied.is_some());
```
