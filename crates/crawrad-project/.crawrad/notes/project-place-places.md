---
id: project-place-places
kind: doc
target_file: src/project_place.rs
line_hint: 21
author: 
created: 
title: "Places"
tags: []
signature: "pub struct Places"
---

The package of a file and the project it belongs to, remembered.

Many parts of the IDE ask this at every key and every click. Answering reads
the manifest of the project and looks at each package in it, too much to do
again while neither manifest changed.

# Examples

```rust
use crawrad_project::project_place::Places;
use std::path::Path;

let places = Places::default();
let first = places.of(Path::new("notes.txt"));
assert_eq!(first, places.of(Path::new("notes.txt")));
```
