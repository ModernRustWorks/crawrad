---
id: web-run-index-html
kind: doc
target_file: src/web_run.rs
line_hint: 31
author: 
created: 
title: "index_html"
tags: []
signature: "pub fn index_html (wasm : & str , live : bool) -> String"
---

Generates the host HTML page that bootstraps the Makepad WebAssembly app.

# Examples

```rust
use crawrad_project::web_run::index_html;

let html = index_html("demo");
assert!(html.contains("<title>demo</title>"));
```

`live` says which of the two pages this is (#155). The page the IDE SERVES
carries `auto_reload.js`, which long-polls `/$watch` and reloads when a new
build lands. The page somebody PUBLISHES must not carry it: a static host
has no `/$watch`, the script reads the error as the server having gone away,
and the page reloads every 500 ms for ever on somebody else's site.
