---
id: commands-push
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "push"
tags: []
signature: "pub fn push (root : & Path) -> Result < String , String >"
---

Sends the branch to its upstream.

It must never wait for a password. A push that needs a credential and
finds no terminal sits there waiting, and the task that runs it is a
thread of the IDE: the panel would hang with nothing to say.
`GIT_TERMINAL_PROMPT=0` makes git fail instead, with its own sentence.

The person's credential HELPER still works -- that is the point of
running their git. What is refused is the prompt nobody can answer.

# Errors

A phrase for the status bar, with git's own words in it: no upstream,
no credential, the remote refused, or nothing to push.

# Examples

```rust
// Proved against a real repository with a local remote in
// `src/test/commands/test.rs`.
```
