---
id: number-format-format-display
kind: doc
target_file: src/number_format.rs
line_hint: 698
author: 
created: 
title: "format_display"
tags: []
signature: "pub fn format_display (text : & str , mask : & str) -> String"
---

A cell's text through a column's `DisplayFormat` mask (#936).

`#` and `0` are digits (`0` always shown), `,` groups thousands, `.` starts the
decimals; text around the digits is kept. A date kept as `YYYY-MM-DD`, with a
time or without, takes a mask of `yyyy`, `yy`, `mm`, `dd`, `hh`, `nn` (minutes)
and `ss`. Any other text, or an empty mask, comes back unchanged.

# Examples

```rust
use crawrad_ir::number_format::format_display;

assert_eq!(format_display("1250", "#,##0.00"), "1,250.00");
assert_eq!(format_display("5", "000"), "005");
assert_eq!(format_display("Recife", "#,##0.00"), "Recife");
assert_eq!(format_display("2026-12-29", "dd/mm/yyyy"), "29/12/2026");
assert_eq!(format_display("2026-12-29T08:05:00", "dd/mm hh:nn"), "29/12 08:05");
```
