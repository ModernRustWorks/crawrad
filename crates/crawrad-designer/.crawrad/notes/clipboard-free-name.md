---
kind: doc
id: clipboard-free-name
---

The first suggested name that nothing answers to.

It checks the document by id and by name, and the paste in flight as well,
because `new_id` asks the document alone and the document does not yet hold the
nodes this transaction is about to add. A taken name is bumped by its trailing
number, so `button3` tries `button4` next.

# Examples

```rust
// Two Buttons pasted in one go: the namer offers the same free name twice,
// and the second is moved along instead of colliding.
// (internal to the clipboard module -- see `Clipboard::paste`)
```
