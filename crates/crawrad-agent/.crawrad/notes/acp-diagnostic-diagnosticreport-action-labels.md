---
id: acp-diagnostic-diagnosticreport-action-labels
kind: doc
target_file: src/acp_diagnostic.rs
line_hint: 89
author: 
created: 
title: "DiagnosticReport::action_labels"
tags: []
signature: "pub fn action_labels (& self) -> Vec < String >"
---

The label of every action the report offers, in order.

# Examples

```rust
use crawrad_agent::acp_diagnostic::DiagnosticReport;

fn first(report: &DiagnosticReport) -> Option<String> {
    report.action_labels().into_iter().next()
}
```
