---
id: slash-commands-slashcommand
kind: doc
target_file: src/slash_commands.rs
line_hint: 24
author: 
created: 
title: "SlashCommand"
tags: []
signature: "pub struct SlashCommand"
---

A registered slash command available in the AI chat input.

# Examples

```rust
use crawrad_agent::SlashCommand;

// The compiled-in commands. User-written ones are discovered from disk
// and are not in this list.
assert!(!SlashCommand::builtins().is_empty());
```
