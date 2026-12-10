---
id: acp-diagnostic-diagnosticcheck-line
kind: doc
target_file: src/acp_diagnostic.rs
line_hint: 52
author: 
created: 
title: "DiagnosticCheck::line"
tags: []
signature: "pub fn line (& self) -> String"
---

The check as one line: its mark, the step it tried, and what happened.

# Examples

```rust
use crawrad_agent::acp_diagnostic::{CheckStatus, DiagnosticCheck, DiagnosticStep};

let check = DiagnosticCheck {
    step: DiagnosticStep::ProgramExists,
    status: CheckStatus::Failed,
    detail: "not on PATH".to_string(),
};
assert!(check.line().starts_with("\u{2715} "));
assert!(check.line().ends_with("not on PATH"));
```
