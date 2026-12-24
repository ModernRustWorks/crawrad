---
id: web-run-build-state
kind: doc
target_file: src/web_run.rs
line_hint: 372
author: 
created: 
title: "BuildState"
tags: []
signature: "pub struct BuildState"
---

How many builds this server has served, and whether one is running.

The page polls for a change, so the whole conversation is two numbers: a
generation, compared with the one the page was given (`given`), and a flag
that lets it write "Rebuilding application..." in the tab's title while it
waits. Compared with what it was GIVEN, and not with what there was when it
asked: a build that lands between two questions is still news.

Atomics and not a channel. The server answers on a thread of its own, one
per request, and the IDE writes from another; nobody waits for anybody, and
a page that misses one tick asks again 500 ms later. The protocol is
`auto_reload.js`'s, which Makepad ships and we already copy into the page —
we are answering a client somebody else wrote, which is why the shape here
is theirs and not ours.

# Examples

```rust
use crawrad_project::web_run::BuildState;
use std::sync::atomic::Ordering;

// A fresh server has served nothing and is building nothing.
let state = BuildState::default();
assert_eq!(state.generation.load(Ordering::SeqCst), 0);
assert!(!state.building.load(Ordering::SeqCst));
```
