---
id: platforms-must-ask
kind: doc
target_file: src/platforms.rs
line_hint: 200
author: 
created: 
title: "must_ask"
tags: []
signature: "pub fn must_ask (member : & Path) -> bool"
---

Whether Run has to ask which platform before it runs (#182).

Only when the project builds for more than one platform and no answer that
still stands is written in it. The second Run goes straight through: being
asked the same question every time is what makes people stop reading dialogs.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::must_ask;

// A folder with no project in it has nothing to ask about.
assert!(!must_ask(Path::new("no-such-folder")));
```
