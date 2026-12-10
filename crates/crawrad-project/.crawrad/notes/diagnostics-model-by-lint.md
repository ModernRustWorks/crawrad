---
id: diagnostics-model-by-lint
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 445
author: 
created: 
title: "by_lint"
tags: []
signature: "pub fn by_lint (diags : & [Diagnostic]) -> Vec < (String , String , usize) >"
---

**How many places each lint was found**, the busiest first (#167).

What a quality page shows: one row per lint with a count, not one row per
place. A thousand findings of one lint is one decision, and a list of a
thousand rows hides it.

Ties keep the name's order, so the page does not reshuffle between runs
over the same findings.

# Examples

```rust
use crawrad_project::diagnostics_model::{by_lint, parse_diagnostics};

let output = concat!(
    r#"{"reason":"compiler-message","message":{"level":"warning","message":"a","code":{"code":"clippy::needless_borrow"},"spans":[]}}"#, "\n",
    r#"{"reason":"compiler-message","message":{"level":"warning","message":"b","code":{"code":"clippy::needless_borrow"},"spans":[]}}"#, "\n",
    r#"{"reason":"compiler-message","message":{"level":"warning","message":"c","code":{"code":"unused_imports"},"spans":[]}}"#, "\n",
);
let found = by_lint(&parse_diagnostics(output));
assert_eq!(found, vec![
    ("clippy".to_string(), "needless_borrow".to_string(), 2),
    ("rust".to_string(), "unused_imports".to_string(), 1),
]);
```
