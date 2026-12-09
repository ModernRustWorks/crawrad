---
id: history-view-historysession-against-commit
kind: doc
target_file: src/history_view.rs
line_hint: 385
author: 
created: 
title: "HistorySession::against_commit"
tags: []
signature: "pub fn against_commit (& self) -> bool"
---

Whether the commit is one of the sides on offer.

It is what the centre view's title and the panel's report are decided by: the
same session serves the local history and the git comparison, so something
has to say which of the two the person asked for.

# Examples

```rust
use crawrad_host::history_view::HistorySession;

assert!(!HistorySession::default().against_commit());
assert!(
    HistorySession::default()
        .with_commit(String::new(), None, 0, 0)
        .against_commit()
);
```
