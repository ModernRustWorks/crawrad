---
id: source-control-ask-discard
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::ask_discard"
tags: []
signature: "pub fn ask_discard (& mut self , at : usize) -> bool"
---

Asks the question a Discard needs, and holds what it is about.

Only the unstaged list, and never an empty one: a question about
nothing is a question the person answers for no reason.

The question exists because this is the one gesture in the panel that
destroys work git has no copy of.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
