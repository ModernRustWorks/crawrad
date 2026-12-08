---
id: color-scheme-file-from-toml
kind: doc
target_file: src/color_scheme_file.rs
line_hint: 89
author: 
created: 
title: "from_toml"
tags: []
signature: "pub fn from_toml (text : & str) -> Result < ImportedScheme , String >"
---

Reads an editor colour scheme back from TOML (#164).

A colour the file does not carry keeps the one its `base` scheme has, so a
file written by an older IDE still imports. A colour that IS there and is
malformed is refused by name instead: silently dropping a colour somebody
typed is the failure an importer gets blamed for.

# Errors

A phrase for the dialog: the text is not TOML, or a colour in it is not a
hex colour.

# Examples

```rust
use crawrad_project::color_scheme_file::from_toml;

let scheme = from_toml("name = \"Half\"\nbase = \"monokai\"\n").unwrap();
assert_eq!(scheme.name, "Half");
```
