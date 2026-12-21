---
id: targets-makepad-glyph-dsl
kind: doc
target_file: src/targets/makepad/glyph.rs
line_hint: 25
author: 
created: 
title: "dsl"
tags: []
signature: "pub fn dsl (field : & str , (x , y , w , h) : (f32 , f32 , f32 , f32) , centred : bool) -> String"
---

Emits the Makepad DSL view definition for a button glyph.

The glyph's view, after the button `field` at `(x, y)`, `w` by `h`, in the
same parent: 5 px in beside a caption, or `centred` on the button when it
has none (#406); always centred on its height, hidden until the sync shows a
picture.

# Examples

```rust
use crawrad_codegen::targets::makepad::glyph::dsl;

let code = dsl("btn1", (10.0, 20.0, 32.0, 30.0), false);
assert!(code.contains("btn1_glyph = <View>"));
assert!(code.contains("margin: { left: 15.0,"));
// No caption: centred on the 32 px button.
assert!(dsl("btn1", (10.0, 20.0, 32.0, 30.0), true).contains("margin: { left: 18.0,"));
```
