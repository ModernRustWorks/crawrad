---
id: phases
kind: doc
target_file: src/lib.rs
line_hint: 56
author: 
created: 
title: "PHASES"
tags: []
signature: "pub const PHASES : [& str ; 6] = [\"Starting the IDE\" , \"Reading the components\" , \"Preparing the palette\" , \"Loading the interface\" , \"Preparing graphics\" , \"Showing the window\" ,]"
---

The steps, in the order the start goes through them.

Six since #221, not three. The first three are the IDE's own opening --
starting, reading the component catalogue, building the palette -- and they
were invisible: the splash reported the SHADERS, which only begin once
Makepad does, so the bar sat at zero through most of a minute and read as a
hang.

And one of the six is the one that was missing by name. Measured on
09/12/2026: the three steps before it take **under 3 ms together** --
2.0 ms to read the components, 0.6 ms for the registry, 0.1 ms for the
palette -- and the bar then sat on "Preparing the palette" for most of a
minute. The time goes into the UI framework's own start, which reads and
applies the whole shell's DSL, makes the window and loads the fonts, and
reports nothing until the shaders begin. "Loading the interface" is that
span, and naming it is the only honest thing the bar can do while it
waits.

# Examples

```rust
use crawrad_splash::PHASES;

assert_eq!(PHASES.len(), 6);
assert_eq!(PHASES[0], "Starting the IDE");
```
