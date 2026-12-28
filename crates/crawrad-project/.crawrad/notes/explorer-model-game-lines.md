---
id: explorer-model-game-lines
kind: doc
target_file: src/explorer_model.rs
line_hint: 127
author: 
created: 
title: "game_lines"
tags: []
signature: "pub fn game_lines (member : & Path) -> Vec < Line >"
---

Lists a game member's files with ownership from its flow.

Scans `src/` recursively for `.rs` files plus `Cargo.toml`, and marks files
owned by `crawrad_game::emit` from the member's `.crawflow`.

# Examples

```rust
use std::path::Path;
use crawrad_project::explorer_model::game_lines;

let lines = game_lines(Path::new("non_existent_game_member_xyz"));
assert!(lines.is_empty());
```
