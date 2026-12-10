---
id: acp-diagnostic-checkstatus-mark
kind: doc
target_file: src/acp_diagnostic.rs
line_hint: 38
author: 
created: 
title: "CheckStatus::mark"
tags: []
signature: "pub fn mark (self) -> & 'static str"
---

The one-character mark a check's status reads as in the report.

It lives here, with the status, and not in the dialog that draws it: the mark
is part of what a status MEANS, so a second reader of the report cannot invent
a different one.

# Examples

```rust
use crawrad_agent::acp_diagnostic::CheckStatus;

assert_eq!(CheckStatus::Passed.mark(), "\u{2713}");
assert_eq!(CheckStatus::NotAttempted.mark(), "\u{2014}");
```
