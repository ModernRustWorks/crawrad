---
id: hostmodel-open-files-json
kind: doc
target_file: src/lib.rs
line_hint: 376
author: 
created: 
title: "HostModel::open_files_json"
tags: []
signature: "pub fn open_files_json (& self , tabs : & editor_tabs :: EditorTabs) -> serde_json :: Value"
---

`editor.list_open_files`: every open file, the one in front flagged.

Each editor tab, any other unsaved buffer, the form and its code: an
agent reads this list to know what is open. It used to list only the files
with unsaved edits plus the form, and flagged the form active while a code
file was in front (#365).

# Examples

```rust
use crawrad_host::HostModel;
use crawrad_host::editor_tabs::EditorTabs;
use std::path::PathBuf;

let mut host = HostModel::default();
let mut tabs = EditorTabs::default();
tabs.open("README.md");
host.set_buffer(PathBuf::from("a.rs"), "code".into());
let json = host.open_files_json(&tabs);
assert_eq!(json["count"], 2);
assert_eq!(json["open_files"][0]["is_dirty"], false);
```
