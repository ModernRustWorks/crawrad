---
id: pty-live-terminal-row-text
kind: doc
target_file: src/pty.rs
line_hint: 200
author: 
created: 
title: "LiveTerminal::row_text"
tags: []
signature: "fn row_text (grid : & Screen , line : i32) -> String"
---

One row of the grid as text, with the blanks at the end taken off.

A panel that draws 120 spaces per line draws nothing and scrolls for ever,
which is why the trim is here and not left to the caller.

A NEGATIVE index is a line of HISTORY: that is how `alacritty_terminal`
addresses what scrolled off, and it is the whole reason `lines_from` is three
lines rather than a second reader.
