---
id: phases
kind: doc
target_file: src/lib.rs
line_hint: 56
author: 
created: 
title: "PHASES"
tags: []
signature: "pub const PHASES : [& str ; 5] = [\"Starting the IDE\" , \"Reading the components\" , \"Preparing the palette\" , \"Preparing graphics\" , \"Showing the window\" ,]"
---

The steps, in the order the start goes through them.

Five since #221, not three. The first three are the IDE's own opening --
starting, reading the component catalogue, building the palette -- and they
were invisible: the splash reported the SHADERS, which only begin once
Makepad does, so the bar sat at zero through most of a minute and read as a
hang.

# Examples

```rust
use crawrad_splash::PHASES;

assert_eq!(PHASES.len(), 5);
assert_eq!(PHASES[0], "Starting the IDE");
```
