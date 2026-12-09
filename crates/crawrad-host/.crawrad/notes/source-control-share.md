---
id: source-control-share
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::share"
tags: []
signature: "fn share (& self , root : & Path , bring_in_first : bool) -> Result < String , String >"
---

Sends the branch out, and brings the other side in first when asked.

Pull BEFORE push, never after: a push refused because the upstream moved is
the ordinary case, and asking the person to press again for something the
IDE could have done is the kind of errand a panel exists to spare them.

# Errors

With git's own words, and with the step it stopped on named -- the commit is
already made when this runs, so the sentence has to say where it got to.

# Examples

```rust
// Proved against a real repository with a local remote in
// `src/test/source_control/test.rs`.
```
