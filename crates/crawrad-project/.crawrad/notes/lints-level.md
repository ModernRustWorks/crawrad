---
id: lints-level
kind: doc
target_file: src/lints.rs
line_hint: 8
author: 
created: 
title: "Level"
tags: []
signature: "pub enum Level"
---

**How loud a lint is**, in the four words `cargo` accepts.

Measured against `cargo metadata`, not read from memory: `force-warn` and
`expect` are rustc levels that the manifest does NOT take, and offering
them in a settings page would produce a manifest cargo refuses to parse.

# Examples

```rust
use crawrad_project::lints::Level;

assert_eq!(Level::of_word("deny"), Some(Level::Deny));
assert_eq!(Level::of_word("force-warn"), None);
assert_eq!(Level::Forbid.written(), "forbid");
```
