---
id: link-localizar-struct
kind: doc
target_file: src/link.rs
line_hint: 65
author: 
created: 
title: "localizar_struct"
tags: []
signature: "pub fn localizar_struct (fonte : & str , nome : & str) -> Option < Local >"
---

Where the `struct` named `nome` is **defined**, if it exists.

# Examples

```rust
use crawrad_codegen::link::localizar_struct;

let src = "pub struct FormMainData { pub count: u32 }";
let loc = localizar_struct(src, "FormMainData");
assert!(loc.is_some());
```

Comments and string literals are masked before searching, so a mention like
`// struct FormMainData` does not count as a definition.
