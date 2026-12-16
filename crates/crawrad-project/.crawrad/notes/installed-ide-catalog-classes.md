---
id: installed-ide-catalog-classes
kind: doc
target_file: src/installed.rs
line_hint: 177
author: 
created: 
title: "ide_catalog_classes"
tags: []
signature: "pub fn ide_catalog_classes () -> Vec < String >"
---

The class name of every component in [`ide_catalog`], in catalogue order.

The New Component wizard checks a new class against this list, so two
components never share a name.

# Examples

```rust
use crawrad_project::installed::ide_catalog_classes;

let classes = ide_catalog_classes();
assert!(!classes.is_empty());
```
