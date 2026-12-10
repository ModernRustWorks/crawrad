---
id: progress-said
kind: doc
target_file: src/progress.rs
line_hint: 35
author: 
created: 
title: "said"
tags: []
signature: "pub fn said () -> Option < Doing >"
---

Gives what is being worked on, or nothing when nothing said so.

# Examples

```rust
use crawrad_os::progress::{done, said, say};

say("notes_panel.rs", 1203, 1949);
assert_eq!(said(), Some(("notes_panel.rs".to_string(), 1203, 1949)));
done();
assert_eq!(said(), None);
```
