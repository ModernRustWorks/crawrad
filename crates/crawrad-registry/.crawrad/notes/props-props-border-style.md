---
id: props-props-border-style
kind: doc
target_file: src/props.rs
line_hint: 1296
author: 
created: 
title: "Props::border_style"
tags: []
signature: "pub fn border_style (default : & 'static str) -> PropDesc"
---

The frame of the form (`BorderStyle`): the usual one, or none.

With `bsNone` the form has no title bar and no border, and draws all of itself.
A form opened with `push()` shows only what it holds when its `color` is not set.

# Examples

```rust
use crawrad_registry::Props;

let p = Props::border_style("bsSizeable");
assert_eq!(p.key, "border_style");
```
