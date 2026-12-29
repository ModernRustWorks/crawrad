---
id: dock-side
kind: doc
target_file: src/dock.rs
line_hint: 194
author: 
created: 
title: "Side"
tags: []
signature: "pub enum Side"
---

Where a panel that is in no group goes back to.

# Examples

```rust
use crawrad_runtime_makepad::dock::Side;
use makepad_widgets::*;

assert_ne!(Side::Left(300.0), Side::Among(live_id!(center)));
```
