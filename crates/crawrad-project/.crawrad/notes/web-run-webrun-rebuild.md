---
id: web-run-webrun-rebuild
kind: doc
target_file: src/web_run.rs
line_hint: 634
author: 
created: 
title: "WebRun::rebuild"
tags: []
signature: "pub fn rebuild (& mut self , root : & Path , package : & str) -> Option < String >"
---

Builds again into the folder already being served, and tells the page
(#155).

**Not a new server.** The page is at a port it was handed; replacing the
server would move the page out from under itself, and the browser would be
left pointing at nothing. The folder stays, the bytes inside it change, and
the page is told to ask for them again.

`None` when nothing is being served — the honest answer to "reload the page"
when there is no page.

A failed rebuild leaves the page with the build it already has, and says so
in the status bar. A page replaced by an error message is a page the person
cannot go back to while they fix the error.

The task is remembered by **id** and not by kind: a finished task has
already left the manager's list by the time its event is drained, so the
kind cannot be asked for afterwards. The id is what survives.

# Examples

```rust
// Driven in `src/test/web_run/test.rs`, against a real server.
```
