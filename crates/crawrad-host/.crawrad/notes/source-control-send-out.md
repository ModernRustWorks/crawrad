---
id: source-control-send-out
kind: doc
target_file: src/source_control.rs
line_hint: 1077
author: 
created: 
title: "SourceControl::send_out"
tags: []
signature: "fn send_out (& self , root : & Path) -> Result < String , String >"
---

Sends the branch out, publishing it when the remote has never seen it.

This is the conserto of a defect the panel shipped with. `git switch
--create` writes no tracking configuration, so a branch started inside the
IDE has no upstream -- and a plain `git push` on it is refused:

```text
fatal: The current branch feature has no upstream branch.
```

That exits **128**, and because `commit_by` has already made the commit by
then, the sentence the person read was `committed, and then the push failed:
...`. The work was safe; the way forward was to go and type git in a
terminal. The IDE could create a branch it could not publish.

With an upstream it is a plain `git push`. Without one it publishes, and it
needs to know WHERE: `commands::remotes` answers that, and there are two
cases git cannot decide and neither can we --

- **no remote at all**: git says `fatal: No configured push destination`,
  which is true and teaches nothing inside an IDE, so the sentence is ours;
- **more than one remote**: which one a new branch belongs on is the person's
  choice. Guessing `origin` would be right most of the time, which is the
  worst kind of wrong.

The Ok value is the word for the panel -- `pushed`, or `published <branch> to
<remote>` -- not git's porcelain, which nobody reads.

# Errors

git's own words when git refused, and our sentence for the two cases above.
