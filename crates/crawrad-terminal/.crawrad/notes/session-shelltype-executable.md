---
id: session-shelltype-executable
kind: doc
target_file: src/session.rs
line_hint: 24
author: 
created: 
title: "ShellType::executable"
tags: []
signature: "pub fn executable (self) -> & 'static str"
---

The program a shell actually is, on this machine (#168).

The first version named only Windows binaries, so on Linux and macOS the
panel offered four shells and every one of them failed to start. `cmd` has
no counterpart off Windows, and the honest substitute is the system shell.

# Examples

```rust
use crawrad_terminal::ShellType;

// Whatever the platform, it names something that can be started.
assert!(!ShellType::Cmd.executable().is_empty());
```
