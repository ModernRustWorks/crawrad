---
id: conflict-conflicted-rebuild
kind: doc
target_file: src/conflict.rs
line_hint: 145
author: 
created: 
title: "Conflicted::rebuild"
tags: []
signature: "fn rebuild (& self , mut decide : impl FnMut (usize) -> Option < Take >) -> String"
---

Puts the file back, asking what to do with each clash in turn.

A clash the answer is `None` for keeps its markers, exactly as git
wrote them: a half-settled file still has to be a file git recognises
as conflicted.
