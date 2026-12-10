---
id: pty-liveterminal-selected
kind: doc
target_file: src/pty.rs
line_hint: 319
author: 
created: 
title: "LiveTerminal::selected"
tags: []
signature: "pub fn selected (& self) -> Option < String >"
---

**What is selected, as text to put on the clipboard** (#200).

`None` when nothing is selected. An EMPTY string is a different
answer: the person swept across a stretch of blank screen, and a panel
that copied "nothing" over their clipboard would have thrown away what
was on it.

The trailing blanks of each line are gone and a wrapped line comes
back as one line, because that is what the terminal decides -- and
because text pasted into a shell must be the command, not the padding
that made it line up.

# Examples

```rust,no_run
# use crawrad_terminal::pty::{GridSize, LiveTerminal};
# use crawrad_terminal::session::ShellType;
# let term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default()).unwrap();
assert!(term.selected().is_none(), "nothing is selected yet");
```
