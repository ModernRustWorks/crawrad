---
id: commands-publish
kind: doc
target_file: src/commands.rs
line_hint: 354
author: 
created: 
title: "publish"
tags: []
signature: "pub fn publish (root : & Path , remote : & str , branch : & str) -> Result < String , String >"
---

Publishes a branch the remote has never seen.

And sets it to follow the copy it creates there.

`--set-upstream` is the whole difference from `push`. A branch started in the
IDE has no upstream, because `git switch --create` writes no tracking
configuration, and a plain `git push` on it is refused:

```text
fatal: The current branch feature has no upstream branch.
To push the current branch and set the remote as upstream, use

    git push --set-upstream origin feature
```

That exits **128**, and the advice it gives is to go and type git somewhere
else — which is the one errand an IDE exists to spare the person.

Measured, in a real repository, in `src/test/commands/test.rs`. The measuring
itself has a trap in it: a branch that came from a `git clone` already has an
upstream, because the clone writes `branch.<name>.remote` at clone time. A
cloned repository therefore proves nothing about this case; the branch has to
be born with `switch --create`.

`--porcelain`, as in `push`, so the answer is a line per ref rather than the
progress text git writes for a human.

# Errors

git's own words: the remote refused, the credential was missing, or a branch
of that name is already there with other commits on it.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
