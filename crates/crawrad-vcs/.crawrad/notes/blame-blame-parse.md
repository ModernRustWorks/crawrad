---
id: blame-blame-parse
kind: doc
target_file: src/blame.rs
line_hint: 55
author: 
created: 
title: "Blame::parse"
tags: []
signature: "pub fn parse (text : & str) -> Blame"
---

Reads `git blame --porcelain` output.

Lines are placed by the final line number the record states, not by a
running count: that is what makes a blame of a range land on the lines
it is about.

# Examples

```rust
use crawrad_vcs::blame::Blame;

let text = "\
1111111111111111111111111111111111111111 1 1 1
author Ada
author-time 1700000000
summary the first line
filename src/lib.rs
\tfn main() {}
";
let blame = Blame::parse(text);
assert_eq!(blame.lines(), 1);
assert_eq!(blame.at(1).map(|c| c.author.as_str()), Some("Ada"));
```
