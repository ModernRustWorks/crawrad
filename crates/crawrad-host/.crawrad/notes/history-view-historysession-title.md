---
id: history-view-historysession-title
kind: doc
target_file: src/history_view.rs
line_hint: 395
author: 
created: 
title: "HistorySession::title"
tags: []
signature: "pub fn title (& self , shown : & std :: path :: Path) -> String"
---

What the centre view is called while this session is open.

`<file> (Working Tree)` for the commit, which is the phrase the reference
uses for exactly this comparison, and the local history keeps its own
`History · <file>`.

The path is the one the caller wants shown — the project-relative name, not
the absolute path — because the title is the only place the person reads
which file they are looking at.

# Examples

```rust
use std::path::Path;

use crawrad_host::history_view::HistorySession;

let session = HistorySession::default();
assert_eq!(session.title(Path::new("src/a.rs")), "History · src/a.rs");

let against = session.with_commit(String::new(), None, 0, 0);
assert_eq!(against.title(Path::new("src/a.rs")), "src/a.rs (Working Tree)");
```
