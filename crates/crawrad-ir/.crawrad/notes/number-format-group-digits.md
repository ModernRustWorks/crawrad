---
id: number-format-group-digits
kind: doc
target_file: src/number_format.rs
line_hint: 460
author: 
created: 
title: "group_digits"
tags: []
signature: "pub fn group_digits (digits : & str) -> String"
---

Formats a string of digits with commas as thousands separators.

# Examples

```
use crawrad_ir::number_format::group_digits;

assert_eq!(group_digits("1234567"), "1,234,567");
assert_eq!(group_digits("123"), "123");
```
