---
id: lints-lints
kind: doc
target_file: src/lints.rs
line_hint: 61
author: 
created: 
title: "Lints"
tags: []
signature: "pub struct Lints"
---

**A manifest's lint settings**, with the rest of the manifest kept whole.

The WHOLE file is held, not the table alone, because `written` has to give
back a `Cargo.toml` the person still recognises: their comments, their
order, their spacing. A settings page that reformatted the manifest on
every change would be a settings page nobody turns on twice.

# Examples

```rust
use crawrad_project::lints::{Level, Lints};

let mut lints = Lints::of_manifest("[package]\nname = \"x\"\n\n[lints.rust]\n# keep this\nunsafe_code = \"forbid\"\n")
    .expect("the manifest parses");
assert_eq!(lints.listed().len(), 1);

lints.set("clippy", "enum_glob_use", Level::Deny, None).expect("set");
let written = lints.written();
assert!(written.contains("# keep this"), "the comment survived");
assert!(written.contains("enum_glob_use = \"deny\""));
```
