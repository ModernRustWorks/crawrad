---
id: generator-emptyhandlers
kind: doc
target_file: src/generator.rs
line_hint: 325
author: 
created: 
title: "EmptyHandlers"
tags: []
signature: "pub enum EmptyHandlers"
---

Whether code generation removes or keeps empty event handlers.

`Remove` runs the pre-pass and prunes unedited stubs on save, Build, or
explicit Generate; `Keep` leaves existing empty handlers untouched when
wiring a new event.

# Examples

```
use crawrad_project::generator::EmptyHandlers;

// Wiring an event keeps the handler wired a moment before, still empty.
assert_ne!(EmptyHandlers::Keep, EmptyHandlers::Remove);
```
