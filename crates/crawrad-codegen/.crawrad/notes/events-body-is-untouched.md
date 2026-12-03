---
id: events-body-is-untouched
kind: doc
target_file: src/events.rs
line_hint: 129
author: 
created: 
title: "body_is_untouched"
tags: []
signature: "pub fn body_is_untouched (body : & str , name : & str) -> bool"
---

Says whether a handler body is still the one the generator wrote.

# Examples

```rust
use crawrad_codegen::events::{body_is_untouched, stub_body};

assert!(body_is_untouched(&stub_body("ligar"), "ligar"));
assert!(body_is_untouched("        
", "ligar"));
assert!(!body_is_untouched("        self.n += 1;
", "ligar"));
```

Blank, or an untouched stub.

The orphan sweep leans on this: when an event is unwired its handler is removed
from the user's file ONLY if the body was never written, because deleting what
somebody typed is unforgivable. Giving the stub a `todo!` would have broken
that sweep SILENTLY -- the body stops being blank, every unwired handler
survives forever, and no test says a word. That coupling is why the "nearly
free" fix in issue #81 was not free.

Both shapes count as untouched: the blank body every file written before
03/12/2026 carries, and the generated `todo!` line.

A `todo!` the USER typed is not matched: the comparison is against the exact
line generated for THAT handler, so a hand-written `todo!("later")` is treated
as code and kept.
