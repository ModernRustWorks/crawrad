---
id: targets-makepad-tab-order-release-disabled-call
kind: doc
target_file: src/targets/makepad/tab_order.rs
line_hint: 60
author: 
created: 
title: "release_disabled_call"
tags: []
signature: "pub fn release_disabled_call (reg : & crawrad_registry :: Registry , doc : & Document , emitted : & [& Node] ,) -> String"
---

Emits the call that takes the keyboard back off a disabled control.

Makepad's own `TextInput` takes the key focus on a click without ever
consulting `disabled` -- its `set_disabled` only toggles the animator -- so a
disabled edit answered a click with a blinking caret. The call goes after the
widgets have seen the event: emitted before them, the very click being refused
would hand the focus straight back.

It reads the `crawrad_tab` array that `tab_key_call` already declared above
it, so it is empty whenever that one is -- nothing may read a list that was
never declared.

# Examples

```rust
use crawrad_codegen::targets::makepad::tab_order::release_disabled_call;
use crawrad_ir::Document;
use crawrad_registry::Registry;

let reg = Registry::builtin();
let doc = Document::new("form", "Form");
assert!(release_disabled_call(&reg, &doc, &[]).is_empty());
```
