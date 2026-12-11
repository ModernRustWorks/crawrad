---
id: progress-say
kind: doc
target_file: src/progress.rs
line_hint: 35
author: 
created: 
title: "say"
tags: []
signature: "pub fn say (what : & str , done : usize , total : usize)"
---

Says what is being worked on, and how far along it is.

# Examples

```rust
use crawrad_os::progress::{done, said, say};

say("notes_panel.rs", 1203, 1949);
assert_eq!(said(), Some(("notes_panel.rs".to_string(), 1203, 1949)));
done();
assert_eq!(said(), None);
```
