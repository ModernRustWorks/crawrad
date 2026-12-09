---
id: source-control-view-branches
kind: doc
target_file: src/source_control.rs
line_hint: 560
author: 
created: 
title: "SourceControl::view_branches"
tags: []
signature: "pub fn view_branches (& self) -> Vec < (String , bool) >"
---

The branches the menu shows: the name, and whether it is the one we are on.

What the person typed in the box filters them, because the menu draws a fixed
number of rows (`BRANCH_ROWS`) and a repository with forty branches must
still be able to reach the fortieth. The same box names a branch to start,
which is the box the reference puts there too: a name that matches nothing is
a name that is free.

The order is git's own, and the current one is marked rather than moved: a
menu that reorders itself as you switch makes the person hunt for the row
they just used.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

// Nothing to show until the menu has been opened against a repository.
assert!(SourceControl::default().view_branches().is_empty());
```
