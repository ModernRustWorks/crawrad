---
kind: doc
id: radio-group-min-row
---

The shortest a row may be drawn.

Below it the mark is taller than the row it sits in, so the options overlap
instead of listing. A row that cannot shrink spills out of a box too small for
it, and spilling is the honest outcome: it shows that it does not fit, where
squeezing silently produced scribble.

# Examples

```rust
use crawrad_runtime_makepad::radio_group::cells;

// A three-option group in a box far too short: the rows hold their height and
// spill, instead of collapsing onto one another.
let c = cells(230.0, 44.0, 3, 1);
let passo = c[1].1 - c[0].1;
assert!(passo >= 14.0, "uma linha nunca desce abaixo do piso");
```
