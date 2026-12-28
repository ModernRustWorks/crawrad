---
id: generator-generate-game
kind: doc
target_file: src/generator.rs
line_hint: 190
author: 
created: 
title: "generate_game"
tags: []
signature: "pub fn generate_game (member : & Path) -> Option < Result < String , String > >"
---

Regenerates a game member's code from its `.crawflow`; `None` when it has none.

The generated files (`src/main.rs`, `src/game/{mod,flow,state}.rs`) are
rewritten; a scene's own file is the user's and only grows. This is how an
edited flow reaches the game: Run calls it before building.

What the game takes from CrawRAD moves to the version of this IDE, as it does
when a form is generated.

# Errors

The flow cannot be read or parsed, does not validate, or a file cannot be written.

# Examples

```rust
use std::path::Path;
use crawrad_project::generator::generate_game;

assert!(generate_game(Path::new("no_such_member")).is_none());
```
