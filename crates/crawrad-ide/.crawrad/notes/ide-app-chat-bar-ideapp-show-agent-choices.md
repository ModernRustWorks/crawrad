---
id: ide-app-chat-bar-ideapp-show-agent-choices
kind: doc
target_file: src/ide_app/chat_bar.rs
line_hint: 312
author: 
created: 
title: "IdeApp::show_agent_choices"
tags: []
signature: "pub fn show_agent_choices (& mut self , cx : & mut Cx)"
---

Shows the agents the chat can be pointed at, with exactly one marked.

# Examples

```rust,ignore
// Draws into the open "+" menu: the shelf decides what is offered.
app.show_agent_choices(cx);
```
