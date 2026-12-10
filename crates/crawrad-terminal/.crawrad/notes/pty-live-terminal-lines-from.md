---
id: pty-live-terminal-lines-from
kind: doc
target_file: src/pty.rs
line_hint: 166
author: 
created: 
title: "LiveTerminal::lines_from"
tags: []
signature: "pub fn lines_from (& self , above : usize) -> Vec < String >"
---

The screen as it would look scrolled up by `above` lines.

`above` of 0 is `lines`; `above` of `scrollback` is the oldest thing the
terminal still remembers.

**More than that is CLAMPED rather than refused.** A scroll gesture that
reaches the top should stop at the top, not fail, and the panel should not have
to know the history's size in order to ask -- which is also what keeps the
decision in one place instead of in every caller.

It and `lines` share ONE row reader, so they cannot drift into two answers
about the same rows. A negative line index is how `alacritty_terminal`
addresses history, which is why reading the scrollback costs three lines and
not a second implementation.

# Examples

```rust
// Driven in src/test/pty/test.rs: `lines_from(0)` is asserted equal to
// `lines()`, and `lines_from(usize::MAX)` equal to the top.
```
