---
id: props-props-border-color
kind: doc
target_file: src/props.rs
line_hint: 1
author: 
created: 
title: "Props::border_color"
tags: []
signature: "pub fn border_color () -> PropDesc"
---

Outline colour of a container (`BorderColor`); transparent is the theme's.

# Examples

```rust
use crawrad_registry::Props;

let p = Props::border_color();
assert_eq!(p.key, "border_color");
```
