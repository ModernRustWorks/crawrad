---
id: commands-blame
kind: doc
target_file: src/commands.rs
line_hint: 301
author: 
created: 
title: "blame"
tags: []
signature: "pub fn blame (root : & Path , path : & str) -> Result < crate :: blame :: Blame , String >"
---

The subject line of the last commit, for the panel to show.

# Errors

A phrase for the status bar; a repository before its first commit has
no last commit, and that is one of them.
**Who last touched each line of one file.**

`--porcelain` is the format git documents for readers, and
[`crate::blame::Blame`] is what reads it. The `--` is not decoration: a
file named like a revision (one called `main`) would otherwise make git
blame the branch.

# Errors

git's own words. A file the repository does not track, and a repository
with no commit yet, both fail here rather than coming back empty: an empty
blame and a refused one are different answers and the panel shows them
differently.

# Examples

```rust,no_run
// A repository is needed, so this one is not run here; the end-to-end
// proof is in `src/test/blame/test.rs`, against a real `git`.
use std::path::Path;

use crawrad_vcs::commands::blame;

let blame = blame(Path::new("."), "README.md").expect("git blames the file");
println!("{} lines, {} commits", blame.lines(), blame.commits());
```
