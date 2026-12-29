---
id: adapter-dataset-datasetadapter-revision
kind: doc
target_file: src/adapter/dataset.rs
line_hint: 185
author: 
created: 
title: "DatasetAdapter::revision"
tags: []
signature: "pub fn revision (& self) -> u64"
---

Grows with every change of the record in front, its values or its state.

A program compares it with the last one it saw to know that there is something
new to show, without comparing the record itself.

# Examples

```rust
use crawrad_binding::DatasetAdapter;

let people = DatasetAdapter::new(&["name"], Vec::new());
let before = people.revision();
people.insert().unwrap();
assert_ne!(people.revision(), before);
```
