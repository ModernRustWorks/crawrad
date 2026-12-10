---
id: ide-app-chat-bar-ideapp-pick-agent-choice
kind: doc
target_file: src/ide_app/chat_bar.rs
line_hint: 333
author: 
created: 
title: "IdeApp::pick_agent_choice"
tags: []
signature: "pub fn pick_agent_choice (& mut self , cx : & mut Cx , actions : & Actions) -> bool"
---

Points the chat at the agent that was clicked, answering whether one was.

# Examples

```rust,ignore
if app.pick_agent_choice(cx, actions) {
    // the chat is talking to someone else now
}
```
