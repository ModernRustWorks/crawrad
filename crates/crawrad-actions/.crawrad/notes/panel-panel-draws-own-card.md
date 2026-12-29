---
id: panel-panel-draws-own-card
kind: doc
target_file: src/panel.rs
line_hint: 141
author: 
created: 
title: "Panel::draws_own_card"
tags: []
signature: "pub fn draws_own_card(self) -> bool"
---

Whether the panel is a whole card wherever it is docked.

The others are open to the rail of icons when they are beside it.

# Examples

```rust
use crawrad_actions::Panel;

assert!(Panel::Chat.draws_own_card());
assert!(!Panel::Inspector.draws_own_card());
```
