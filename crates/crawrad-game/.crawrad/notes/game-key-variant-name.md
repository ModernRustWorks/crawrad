---
id: game-key-variant-name
kind: doc
target_file: src/flow.rs
line_hint: 168
author: 
created: 
title: "Key::variant_name"
tags: []
signature: "pub const fn variant_name(self) -> &'static str"
---

Returns the Rust variant name as a static string.

# Examples

```rust
use crawrad_game::Key;

assert_eq!(Key::Space.variant_name(), "Space");
```
