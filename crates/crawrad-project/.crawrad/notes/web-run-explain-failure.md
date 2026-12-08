---
id: web-run-explain-failure
kind: doc
target_file: src/web_run.rs
line_hint: 94
author: 
created: 
title: "explain_failure"
tags: []
signature: "pub fn explain_failure (report : & str) -> String"
---

A wasm build's failure, said in words the person can act on (#158).

Only the missing target gets its own sentence, because it is the one
failure that is not theirs; every other report is passed through
untouched, with the compiler's own words.

# Examples

```rust
use crawrad_project::web_run::explain_failure;

let mine = "error[E0308]: mismatched types\n";
assert_eq!(explain_failure(mine), mine);
```
