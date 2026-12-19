---
id: game-scene-file
kind: doc
target_file: src/picture.rs
line_hint: 147
author: 
created: 
title: "scene_file"
tags: []
signature: "pub fn scene_file(scene_name: &str) -> String"
---

Returns the relative Rust source path (`src/game/<snake>.rs`) for a scene name.

# Examples

```rust
use crawrad_game::scene_file;

assert_eq!(scene_file("GameOver"), "src/game/game_over.rs");
```
