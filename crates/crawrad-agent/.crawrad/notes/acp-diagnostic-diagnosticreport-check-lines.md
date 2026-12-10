---
id: acp-diagnostic-diagnosticreport-check-lines
kind: doc
target_file: src/acp_diagnostic.rs
line_hint: 84
author: 
created: 
title: "DiagnosticReport::check_lines"
tags: []
signature: "pub fn check_lines (& self) -> Vec < String >"
---

Every check as a line, in the order the report ran them.

# Examples

```rust
use crawrad_agent::acp_diagnostic::DiagnosticReport;

fn count(report: &DiagnosticReport) -> usize {
    report.check_lines().len()
}
```
