---
id: terminalmodel-interrupt
kind: doc
target_file: src/lib.rs
line_hint: 94
author: 
created: 
title: "TerminalModel::interrupt"
tags: []
signature: "pub fn interrupt (& self) -> bool"
---

Stops what the active tab runs, and says whether there was a shell to tell.

The answer is the point. The panel's tabs are not all live shells: a tab can
be the welcome text, or the transcript of a command that has already
finished. Pressing the key over one of those must not draw "stopped" on the
screen, because a panel that reports stopping something it never touched has
lied to the person about the one thing they pressed the key for.

So `false` here is not a failure to report. It means *nothing was running* —
and the caller says nothing rather than something untrue.

# Examples

```rust
// A tab with a live shell answers true; the welcome tab answers false.
// Both are measured in `src/test/terminal/test.rs`, and the byte that
// travels is proved against a real pty in `src/test/pty/test.rs`.
```
