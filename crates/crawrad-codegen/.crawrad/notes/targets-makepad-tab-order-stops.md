---
id: targets-makepad-tab-order-stops
kind: doc
target_file: src/targets/makepad/tab_order.rs
line_hint: 22
author: 
created: 
title: "stops"
tags: []
signature: "fn stops < 'a > (reg : & crawrad_registry :: Registry , doc : & Document , emitted : & [& 'a Node] ,) -> Vec < (Vec < i64 > , usize , & 'a Node) >"
---

The form's Tab stops, already in Tab order.

A stop is a control with a place in the sequence whose own widget can hold the
keyboard. A container is left out unless it names which of its widgets takes
the keyboard, because focusing a view would leave the keyboard on no control.

One truth, read twice: by the Tab call that walks the stops, and by the call
that takes the keyboard back off a disabled control. Two copies of this rule
could disagree about which control can hold the keyboard, and the pair would
then answer a click one way and the Tab key another.
