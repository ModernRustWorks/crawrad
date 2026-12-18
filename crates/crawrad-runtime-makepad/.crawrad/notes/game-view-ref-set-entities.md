---
id: game-view-ref-set-entities
kind: doc
target_file: src/game.rs
line_hint: 429
author: 
created: 
title: "GameViewRef::set_entities"
tags: []
signature: "pub fn set_entities(&self, cx: &mut Cx, entities: Vec<Entity>)"
---

Replaces the entity list to draw and schedules a redraw.

# Examples

```rust,no_run
use crawrad_runtime_makepad::game::GameViewRef;
use makepad_widgets::Cx;

fn clear(view: &GameViewRef, cx: &mut Cx) {
    view.set_entities(cx, Vec::new());
}
```
