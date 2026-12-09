---
id: pty-live-terminal-resize
kind: doc
target_file: src/pty.rs
line_hint: 177
author: 
created: 
title: "LiveTerminal::resize"
tags: []
signature: "pub fn resize (& mut self , size : GridSize)"
---

Tells the shell the grid is a different size now (#200).

TWO things are told, and leaving either out is a defect of its own. The parser
is resized, so the next line wraps where the panel's edge actually is. And
**the pty is resized too** -- which is the half a PROGRAM asks about: `cargo`
lays out its columns from the width the pty reports, and anything full-screen
redraws itself from it. A parser resized on its own would re-wrap text the
shell had already wrapped somewhere else, and the panel would be arguing with
itself.

This is the third item of #200's list: *"The pty is told a size once. A panel
the person drags wider does not tell the shell, so output wraps where the shell
thinks the edge is, not where it is."*

**A size of zero in either direction is IGNORED** rather than passed on. A
panel in the frame before its first layout measures zero, and a terminal of
zero columns is one that cannot be drawn in or reasoned about:
`alacritty_terminal` clamps it, and the shell on the other side is told
something no real window ever reports.

A size equal to the current one is dropped too, so the caller can ask on every
frame without thinking about it. One place decides, and the caller cannot
forget to compare.

# Examples

```rust
// Proved against a real shell in a real pty: after a resize to 64 columns the
// shell is ASKED its own width and answers 64 -- `stty size` on Unix, and
// PowerShell's RawUI on Windows, because `mode con`'s labels are translated.
// In `src/test/pty/test.rs`.
```
