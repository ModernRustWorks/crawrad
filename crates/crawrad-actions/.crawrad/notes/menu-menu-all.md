---
id: menu-menu-all
kind: doc
target_file: src/menu.rs
line_hint: 65
author: 
created: 
title: "Menu::ALL"
tags: []
signature: "pub const ALL : & 'static [Self] = & [Self :: File , Self :: Edit , Self :: View , Self :: Go , Self :: Refactor , Self :: Project , Self :: Run , Self :: Terminal , Self :: Component , Self :: Tools , Self :: Help ,]"
---

The top bar menus from left to right in display order.

The bar, left to right. `Terminal` sits right after `Run`, where the
classic layout puts it: running something and watching it run are
neighbours. Before it had a menu of its own, the only door to the terminal
was a gear-menu item called "Tasks".

# Examples

```rust
use crawrad_actions::menu::Menu;

assert_eq!(Menu::ALL.len(), 11);
let titles: Vec<&str> = Menu::ALL.iter().map(|m| m.title()).collect();
let run = titles.iter().position(|t| *t == "Run").unwrap();
assert_eq!(titles[run + 1], "Terminal");
```
