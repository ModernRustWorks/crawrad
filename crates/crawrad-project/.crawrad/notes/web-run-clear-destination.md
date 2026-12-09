---
id: web-run-clear-destination
kind: doc
target_file: src/web_run.rs
line_hint: 267
author: 
created: 
title: "clear_destination"
tags: []
signature: "pub fn clear_destination (into : & Path) -> Result < () , String >"
---

Makes the folder ready to receive a page, or refuses to touch it.

Three answers, and the third is the one that matters:

- a folder of ours — it carries [`PUBLISH_MARKER`] — is **emptied**;
- an **empty** folder is left alone, because there is nothing in it to lose;
- **anything else is refused**, with a sentence, having deleted nothing.

A publisher that clears whatever folder it is pointed at is one typo away
from taking somebody's work, and the typo is theirs to survive, not to
regret. The marker is the only thing that gives permission, and nothing
writes it but a publish of ours.

Emptying at all is not tidiness. Publishing twice has to leave the SECOND
build behind and not the two mixed: a stale `.wasm` beside a fresh
`index.html` is a page that half works and says nothing about why.

# Errors

When the path is a file rather than a folder, and when the folder holds
something that no publish of ours wrote.

# Examples

```rust
use crawrad_project::web_run::clear_destination;
use std::path::Path;

// A folder that was never there is ready by definition.
let nowhere = std::env::temp_dir().join("crawrad-publish-doc-example");
let _ = std::fs::remove_dir_all(&nowhere);
assert!(clear_destination(&nowhere).is_ok());
```
