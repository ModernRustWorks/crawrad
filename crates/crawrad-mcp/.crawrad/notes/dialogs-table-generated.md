---
id: dialogs-table-generated
kind: doc
target_file: src/dialogs_table.rs
line_hint: 313
author: 
created: 
title: "GENERATED"
tags: []
signature: "pub const GENERATED : [DialogSpec ; 31] = [ITEMS , LINES , RENAME , NAME , CLONE , COMPONENT_RENAME , ACTIONS , STANDARD , IMAGELIST , ADDICON , PLATFORM , QUIT , RECOVER , PROJECT_OPTIONS , COLOR , CREATING , ICONS , MEMORY , ENVIRONMENT , ABOUT , MODEL_EFFORT , ACP_DIAGNOSTIC , NOTE , GOTO , QUICK_OPEN , INHERIT_FORM , NEW_COMPONENT , BUILD_RUN , PERMISSION , TEMPLATES , SAVE_TEMPLATE ,]"
---

Every generated dialog.

# Examples

```rust
use crawrad_mcp::dialogs_table::GENERATED;

assert!(GENERATED.iter().any(|d| d.name == "inherit_form"));
```
