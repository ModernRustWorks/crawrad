---
id: commands-commit
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "commit"
tags: []
signature: "pub fn commit (root : & Path , message : & str) -> Result < String , String >"
---

Commits what is staged, with that message (#153).

The message goes through a FILE and not `-m`: a quote, a newline or a
non-ASCII character in a message has broken more integrations than any
other field in git, and a file has no such questions.

# Errors

A phrase for the status bar, with git's own words in it. An empty
message is refused before git is run, because git's own refusal
mentions an editor the person never opened.

# Examples

```rust
// It writes to the repository; see `src/test/commands/test.rs`,
// which commits a message with newlines, a quote and an em dash.
```
