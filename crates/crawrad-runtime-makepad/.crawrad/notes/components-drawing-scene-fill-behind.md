---
id: components-drawing-scene-fill-behind
kind: doc
target_file: src/components/drawing.rs
line_hint: 67
author: 
created: 
title: "Scene::fill_behind"
tags: []
signature: "pub fn fill_behind (& self, c : & MakepadCtl) -> [f32 ; 4]"
---

What the canvas paints behind this control (#33).

The nearest ancestor that fills its own rectangle wins, else the form's paper.
The generator asks the same question of the document; the answer is a different
colour on purpose, because the canvas's paper and the app's form background are
different colours. The geometry is shared, the palette is not.

# Examples

```ignore
let behind = scene.fill_behind(c);
```
