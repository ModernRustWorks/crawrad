---
id: targets-makepad-glyph-dsl
kind: doc
target_file: src/targets/makepad/glyph.rs
line_hint: 25
author: 
created: 
title: "dsl"
tags: []
signature: "pub fn dsl (field : & str , (x , y , w , h) : (f32 , f32 , f32 , f32)) -> String"
---

Emits the Makepad DSL view definition for a button glyph.

The glyph's view, after the button `field` at `(x, y)`, `w` by `h`, in the
same parent and as large as the button. The picture and `room`, an unseen copy
of the caption, are centred in it together; it is hidden until the sync shows
a picture.

# Examples

```rust
use crawrad_codegen::targets::makepad::glyph::dsl;

let code = dsl("btn1", (10.0, 20.0, 90.0, 30.0));
assert!(code.contains("btn1_glyph = <View>"));
assert!(code.contains("width: 90, height: 30"));
```
