---
id: commands-switch-to
kind: doc
target_file: src/commands.rs
line_hint: 290
author: 
created: 
title: "switch_to"
tags: []
signature: "pub fn switch_to (root : & Path , branch : & str) -> Result < String , String >"
---

Moves to another branch.

`switch` and not `checkout`, and the reason is measured. When the name is a
real branch the two agree — git prefers the ref, even with a file of that
same name beside it. They part company when the name is **not** a branch:

- `git checkout <name>` reads it as a path, restores that file from the
  index — throwing away the person's changes to it — and exits 0, saying
  `Updated 1 path from the index`. No panel would show that as a failure.
- `git switch <name>` answers `fatal: invalid reference` and touches
  nothing.

A branch name that is not there is the ordinary case, not the exotic one: a
typo, or a name the panel read before someone else deleted the branch.

# Errors

git's own words. The refusal that matters is the one about work that would
be lost, and it reaches the person unedited: only they can decide what to do
with their changes.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
