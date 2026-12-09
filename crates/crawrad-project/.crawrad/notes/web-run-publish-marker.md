---
id: web-run-publish-marker
kind: doc
target_file: src/web_run.rs
line_hint: 248
author: 
created: 
title: "PUBLISH_MARKER"
tags: []
signature: "pub const PUBLISH_MARKER : & str = ".crawrad-web-publish""
---

The file that says a folder is ours to replace.

Publishing twice has to leave the SECOND build behind, not the two mixed: a
stale `.wasm` beside a fresh `index.html` is a page that half works, and the
person has no way to see which half. So a publish empties its folder first.

A program that empties folders needs to be very sure whose folder it is.
This marker is that certainty: no marker, no deleting, and a sentence
instead. An empty folder is fine too -- there is nothing to lose in one.

# Examples

```rust
use crawrad_project::web_run::PUBLISH_MARKER;

// A name nobody types by accident, and one that sorts out of the way.
assert!(PUBLISH_MARKER.starts_with('.'));
```
