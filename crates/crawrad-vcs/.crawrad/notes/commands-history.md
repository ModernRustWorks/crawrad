---
id: commands-history
kind: doc
target_file: src/commands.rs
line_hint: 258
author: 
created: 
title: "history"
tags: []
signature: "pub fn history (root : & Path , limit : usize) -> Result < Vec < crate :: log :: Commit > , String >"
---

The commits behind the checked-out branch, newest first.

`limit` is what the panel can draw. There is no way to ask git for "all of
it" here, and a reason: a repository with a hundred thousand commits would
have every one of them read, parsed and allocated so that a list of twelve
rows could throw the rest away.

The shape of the answer is `crate::log::FORMAT`, read by `crate::log::parse`.
`-z` ends each record with a NUL, so a subject with a newline in it -- which
`%s` cannot produce, but a future `%B` could -- still ends where git says it
ends.

**An unborn repository answers an EMPTY LIST, not an error.** `git log` there
fails with *your current branch 'main' does not have any commits yet*, and
that is not a failure to put in the status bar: the branch exists, nothing has
been committed to it, and an empty history is the honest picture. The same
decision as `branches`, for the same reason.

# Errors

A phrase for the status bar, when git could not be run or refused for any
other reason -- a broken repository, or a `root` that is not one.

# Examples

```rust
// Proved against a real repository, built by the test with the person's own
// git, in `src/test/commands/test.rs`.
```
