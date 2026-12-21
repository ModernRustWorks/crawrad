---
id: targets-shared-byte-string
kind: doc
target_file: src/targets/shared.rs
line_hint: 766
author: 
created: 
title: "byte_string"
tags: []
signature: "pub fn byte_string (bytes : & [u8]) -> String"
---

Bytes as one byte-string literal, so a picture is one line of code.

A form's picture goes into `designer.rs` as `b"..."`: rustfmt never splits
a string literal, so the picture is ONE line and changing it changes one
line of a diff (#398). Printable ASCII stays itself, `"` and `\` are
escaped, every other byte is `\xNN`.

# Examples

```rust
use crawrad_codegen::targets::shared::byte_string;

assert_eq!(byte_string(&[0x89, b'P', b'N', b'G']), "b\"\\x89PNG\"");
assert_eq!(byte_string(b"a\"b\\c\n"), "b\"a\\\"b\\\\c\\x0a\"");
```
