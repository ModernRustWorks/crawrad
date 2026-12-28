---
id: adapter-locate-from
kind: doc
target_file: src/adapter.rs
line_hint: 70
author: 
created: 
title: "locate_from"
tags: []
signature: "pub fn locate_from (overridden : Option < PathBuf > , exe_dir : Option < & Path > , user_dir : Option < & Path > ,) -> Result < PathBuf , AdapterMissing >"
---

Locates the adapter from an override, the IDE folder and the user folder.

[`locate`] with its inputs given: the override, the IDE's folder, and the
folder of what was installed for this user.
The `PATH` is never searched.

# Examples

```rust
use crawrad_dap::adapter::locate_from;

let err = locate_from(None, None, None).unwrap_err();
assert!(err.looked_at.is_empty());
```

# Errors

Returns [`AdapterMissing`] if no adapter file is found in the candidate locations.
