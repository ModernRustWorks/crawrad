---
id: history-view-commit-origin
kind: doc
target_file: src/history_view.rs
line_hint: 247
author: 
created: 
title: "COMMIT_ORIGIN"
tags: []
signature: "pub const COMMIT_ORIGIN : & str = \"Commit\""
---

What the row of an injected side calls itself in the Origin column.

`Save` and `External` are the local store's two origins; a side that came
from git is neither, and saying so is how the list stays honest about which
of its rows is the commit.

# Examples

```rust
use crawrad_host::history_view::{COMMIT_ORIGIN, HistorySession};

let session = HistorySession::default().with_commit("one\n".into(), None, 0, 0);
assert_eq!(session.rows[0].origin, COMMIT_ORIGIN);
```
