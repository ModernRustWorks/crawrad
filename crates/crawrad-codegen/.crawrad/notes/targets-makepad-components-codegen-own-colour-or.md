---
id: targets-makepad-components-codegen-own-colour-or
kind: doc
target_file: src/targets/makepad/components/codegen.rs
line_hint: 240
author: 
created: 
title: "own_colour_or"
tags: []
signature: "pub fn own_colour_or (node : & Node , chrome : & str) -> Option < String >"
---

The colour a container really paints behind its children.

It answers [`MakepadComponentCodegen::fills_background`].

The user's own `Color` wins when `ParentColor` is off and the colour is not
transparent; otherwise the class's own chrome, which is the very literal its
emitter writes into the DSL. Both sides read one constant per class, so they
cannot drift apart without the compiler saying so.

# Examples

```rust,no_run
use crawrad_codegen::targets::makepad::components::codegen::own_colour_or;
use crawrad_ir::Node;

fn example(node: &Node) {
    // A Panel with no colour of its own still paints its chrome.
    let behind = own_colour_or(node, "#252538");
    assert_eq!(behind.as_deref(), Some("#252538"));
}
```
