---
id: pty-live-terminal-scrollback
kind: doc
target_file: src/pty.rs
line_hint: 150
author: 
created: 
title: "LiveTerminal::scrollback"
tags: []
signature: "pub fn scrollback (& self) -> usize"
---

How many lines are above the screen, waiting to be scrolled to.

**It was never zero, and #200 was wrong about the cause.** The issue says *"the
grid is what fits; what scrolled off is gone"*. Nothing was gone:
`alacritty_terminal`'s own `Config::default` keeps **10 000 lines** of history,
so every line that scrolled off had been in memory all along. It was thrown
away on the way to the screen, by `lines`, which reads the visible rows and no
others.

Measured before it was written: a shell with a six-line grid, asked to echo
twenty-one lines, showed none of the first and held **62** lines of history.

# Examples

```rust
// Proved against a real shell in `src/test/pty/test.rs`: the first line is
// NOT on the screen, and `lines_from(scrollback())` brings it back.
```
