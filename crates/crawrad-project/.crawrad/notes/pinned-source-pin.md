---
id: pinned-source-pin
kind: doc
target_file: src/pinned_source.rs
line_hint: 1
author: 
created: 
title: "pin"
tags: []
signature: "pub fn pin (member : & Path , to : & Pin) -> Result < bool , String >"
---

Pins every CrawRAD crate a project names by path.

The manifests then name the public repository, and the workspace's
`.cargo/config.toml`, which stays out of git, points them back at this
machine's copy. Answers whether anything was written.

A project inside CrawRAD's own folder (the examples) keeps its paths, and so
does one whose `.cargo/config.toml` is in git: that file is the team's.

# Errors

When a manifest cannot be read as TOML or a file cannot be written.

# Examples

```rust
use crawrad_project::pinned_source::{Pin, pin};
use std::path::Path;

let to = Pin { key: "tag", version: "v0.1.4".into(), local: "crawrad".into() };
assert_eq!(pin(Path::new("no-such-project"), &to), Ok(false));
```
