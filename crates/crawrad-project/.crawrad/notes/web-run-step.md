---
id: web-run-step
kind: doc
target_file: src/web_run.rs
line_hint: 20
author: 
created: 
title: "Step"
tags: []
signature: "pub enum Step < 'a >"
---

Something a browser Run just did, on its way to the page (#159).

Two kinds because there are two voices: cargo's own lines, which the Run
card already knows how to read, and the steps the IDE takes itself —
installing the target, packaging, serving — which it had no way of
hearing.

# Examples

```rust
use crawrad_project::web_run::Step;

let step = Step::Stage { action: "Packaging", what: "demo as a page" };
assert!(matches!(step, Step::Stage { .. }));
```
