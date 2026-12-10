---
id: diagnostics-model-lint-of
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 431
author: 
created: 
title: "lint_of"
tags: []
signature: "pub fn lint_of (code : & str) -> Option < (& str , & str) >"
---

**The tool and the lint's own name**, split out of cargo's code (#167).

This is the bridge between a finding and the `[lints]` table: the table is
keyed by tool, and cargo writes the tool into the code. A bare name is
rustc's, which the table calls `rust` -- the word `rustc` is not a tool
name the manifest takes.

`None` for anything that is not a lint. A type error's code is `E0308`,
and offering to set a level for it would write a manifest cargo refuses.

# Examples

```rust
use crawrad_project::diagnostics_model::lint_of;

assert_eq!(lint_of("clippy::enum_glob_use"), Some(("clippy", "enum_glob_use")));
assert_eq!(lint_of("unused_imports"), Some(("rust", "unused_imports")));
assert_eq!(lint_of("E0308"), None);
```
