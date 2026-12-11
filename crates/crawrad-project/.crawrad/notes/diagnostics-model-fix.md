---
id: diagnostics-model-fix
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 499
author: 
created: 
title: "Fix"
tags: []
signature: "pub struct Fix"
---

**Something cargo offered to do** about a finding (#167).

One fix can be SEVERAL edits: `clippy::needless_return` moves the
expression and deletes the semicolon, and doing one without the other
leaves code that does not compile. They travel together for that reason.

# Examples

```rust
use crawrad_project::diagnostics_model::parse_diagnostics;

let line = concat!(
    r#"{"reason":"compiler-message","message":{"level":"warning","#,
    r#""message":"unused import","code":{"code":"unused_imports"},"spans":[],"#,
    r#""children":[{"level":"help","message":"remove the whole `use` item","#,
    r#""spans":[{"file_name":"src/lib.rs","line_start":1,"column_start":1,"#,
    r#""is_primary":true,"byte_start":0,"byte_end":30,"#,
    r#""suggested_replacement":"","suggestion_applicability":"MachineApplicable"}]}]}}"#,
);
let found = parse_diagnostics(line);
assert_eq!(found[0].fixes.len(), 1);
assert_eq!(found[0].fixes[0].what, "remove the whole `use` item");
assert!(found[0].fixes[0].sure, "cargo called it machine applicable");
```
