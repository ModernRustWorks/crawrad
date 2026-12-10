---
id: commands-unborn
kind: doc
target_file: src/commands.rs
line_hint: 271
author: 
created: 
title: "unborn"
tags: []
signature: "fn unborn (why : & str) -> bool"
---

Whether git's refusal is the one that means "nothing committed yet".

Read from the sentence and not from an exit code, because git exits 128
for this and for a dozen real failures. The two phrases are git's own,
across the versions this has been measured on.
