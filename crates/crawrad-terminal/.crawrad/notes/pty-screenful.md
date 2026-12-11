---
id: pty-screenful
kind: doc
target_file: src/pty.rs
line_hint: 102
author: 
created: 
title: "Screenful"
tags: []
signature: "pub struct Screenful"
---

What one frame of a live terminal shows.

The rows, the cursor and the history's size are read in ONE lock: read
apart, the shell can write between the reads and the cursor lands on a
line that is no longer there.

# Examples

```
use crawrad_terminal::pty::Screenful;
let empty = Screenful { rows: vec![], cursor: None, history: 0 };
assert!(empty.cursor.is_none());
```
