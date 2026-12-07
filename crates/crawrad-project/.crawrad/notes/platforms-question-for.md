---
id: platforms-question-for
kind: doc
target_file: src/platforms.rs
line_hint: 240
author: 
created: 
title: "question_for"
tags: []
signature: "pub fn question_for (member : & Path) -> String"
---

What the IDE says when it asks which platform to run on.

In the project's own name, so the dialog is about THIS project and not about
a setting somewhere.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::question_for;

assert_eq!(
    question_for(Path::new("C:/code/both_ways")),
    "both_ways builds for more than one platform."
);
```
