---
id: panel-panel-draws-own-header
kind: doc
target_file: src/panel.rs
line_hint: 126
author: 
created: 
title: "Panel::draws_own_header"
tags: []
signature: "pub fn draws_own_header (self) -> bool"
---

Whether the panel draws its own header, with no title from the shell.

That is the Components stack, the chat, the Data Explorer's two panels and
every panel of the area under the editor.

# Examples

```rust
use crawrad_actions::Panel;

assert!(Panel::Chat.draws_own_header());
assert!(Panel::Terminal.draws_own_header());
assert!(!Panel::Explorer.draws_own_header());
```
