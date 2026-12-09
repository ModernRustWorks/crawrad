---
id: commands-committed-at
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "committed_at"
tags: []
signature: "pub fn committed_at (root : & Path , path : & str) -> Option < u64 >"
---

When the last commit that touched this file was made, in Unix seconds.

The diff list names each side it can compare against, and names them by
date: a side with no date, in a column of dates, reads as a defect rather
than as "the commit". `%ct` is the commit time on the same clock the local
copies are kept on, so one formatter serves both kinds of side.

The `--` is not decoration. Without it, a path that is also a valid revision
name — a file called `main` — makes git answer about the branch instead of
about the file, and the date is then wrong with nothing having failed.

Nothing, rather than an error, when the file is not in a commit, when the
repository has no commit yet, or when git could not be asked: all three mean
*this side has no date*.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
