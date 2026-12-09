---
id: history-view-historysession-with-commit
kind: doc
target_file: src/history_view.rs
line_hint: 362
author: 
created: 
title: "HistorySession::with_commit"
tags: []
signature: "pub fn with_commit (mut self , text : String , at : Option < u64 > , now : u64 , offset : i64) -> Self"
---

Puts the commit in front of the local copies, and selects it.

It becomes one more side to compare the working buffer against.

This is the whole seam between git and the centre view. The diff, the block
navigation, the restore and the drawn rows are the ones the local History
already proved; what changes is where ONE side's text came from. A second
diff screen for git would drift from this one, and the drift would show up
as two answers about the same file.

`text` empty is not a missing side: a file the commit does not have is a file
whose every line is new, which is exactly an empty left side. `at` is when
that commit was made; without one the row still names itself, because a side
that cannot be dated is still a side.

# Examples

```rust
use crawrad_host::history_view::HistorySession;

let session = HistorySession::default().with_commit("one\n".into(), None, 0, 0);
assert_eq!(session.copy(), "one\n");
assert_eq!(session.selected, Some(0));
assert!(session.against_commit());
```
