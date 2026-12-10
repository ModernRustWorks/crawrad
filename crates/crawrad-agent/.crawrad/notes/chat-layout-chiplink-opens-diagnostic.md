---
id: chat-layout-chiplink-opens-diagnostic
kind: doc
target_file: src/chat_layout.rs
line_hint: 433
author: 
created: 
title: "ChipLink::opens_diagnostic"
tags: []
signature: "pub fn opens_diagnostic (self , live_failed : bool) -> bool"
---

Whether clicking the agent chip in this state opens the diagnostic.

`Failed` and `Cli` both say something went wrong with the preferred path, so
the chip becomes the way in. `live_failed` is the live connection's own verdict,
which overrides a chip that still reads as fine.

# Examples

```rust
use crawrad_agent::chat_layout::ChipLink;

assert!(ChipLink::Failed.opens_diagnostic(false));
assert!(ChipLink::Cli.opens_diagnostic(false));
assert!(!ChipLink::Acp.opens_diagnostic(false));
assert!(ChipLink::Acp.opens_diagnostic(true));
```
