---
id: data-dir-data-dir
kind: doc
target_file: src/data_dir.rs
line_hint: 1
author: 
created: 
title: "data_dir"
tags: []
signature: "pub fn data_dir (program : & str) -> PathBuf"
---

The folder where `program` keeps the data of the person using it.

The folder where the program is installed may not accept a file, as `Program Files`
does not. This one always does: `%LOCALAPPDATA%\program` on Windows,
`~/Library/Application Support/program` on macOS and `~/.local/share/program`
(or `$XDG_DATA_HOME`) on Linux. On a phone it is inside the folder the system keeps
for the app, which goes away with it. It is not created here.

# Examples

```rust
let file = crawrad_runtime::data_dir::data_dir("Home Budget").join("budget.db");
let url = format!("sqlite:{}", file.display());
assert!(url.ends_with("budget.db"));
```
