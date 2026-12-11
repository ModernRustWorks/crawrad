---
id: ide-app-chat-bar-ideapp-get-active-agent-name
kind: doc
target_file: src/ide_app/chat_bar.rs
line_hint: 429
author: 
created: 
title: "IdeApp::get_active_agent_name"
tags: []
signature: "pub fn get_active_agent_name (& self) -> String"
---

The display name of the agent the config names, for the chat to sign with.

The decision is `crawrad_agent::agent_profile::display_name_of`; this is the
shell's way to it, used from five places.

# Examples

```rust,ignore
let who = app.get_active_agent_name();
```
