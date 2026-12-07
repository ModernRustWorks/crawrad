---
id: platforms-platformfamily-from-key
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::from_key"
tags: []
signature: "pub fn from_key (key : & str) -> Option < Self >"
---

The manifest word back into a family, or `None` if this IDE does not know it.

A project written by a newer CrawRAD must not be read as something else, so
an unknown word is never guessed.

# Examples

```rust
use crawrad_project::platforms::PlatformFamily;

assert_eq!(PlatformFamily::from_key("web"), Some(PlatformFamily::Web));
assert_eq!(PlatformFamily::from_key("holodeck"), None);
```
