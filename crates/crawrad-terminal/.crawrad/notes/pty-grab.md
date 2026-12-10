---
id: pty-grab
kind: doc
target_file: src/pty.rs
line_hint: 71
author: 
created: 
title: "Grab"
tags: []
signature: "pub enum Grab"
---

**What a gesture over the grid selects** (#200).

The four kinds are `alacritty_terminal`'s own, named here for what the
person DID rather than for the shape it makes. The expansion is not ours:
where a word ends, what a wrapped line counts as, and which half of a wide
character a click landed on are all decided by the terminal, which already
decides them for every other terminal built on it.

# Examples

```rust
use crawrad_terminal::pty::Grab;

assert_eq!(Grab::default(), Grab::Cells);
```
