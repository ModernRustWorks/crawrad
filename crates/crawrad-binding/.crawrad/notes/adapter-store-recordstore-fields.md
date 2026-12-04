---
id: adapter-store-recordstore-fields
kind: doc
target_file: src/adapter/store.rs
line_hint: 15
author: 
created: 
title: "RecordStore::fields"
tags: []
signature: "fn fields (& self) -> Vec < FieldDescriptor >"
---

The store's schema, as typed field descriptors.

This is the **single** schema seam. [`RecordStore::columns`] is a
default implementation deriving the names from it, so a store declares
its schema once and cannot drift between two parallel paths.

It replaces `columns` as the required method, which is a breaking change
for any out-of-repo implementor. There are none: `MemoryStore` and
`portadb`'s `Dataset` are the only two, both in this repository.

# Examples

```rust
use crawrad_binding::{FieldType, MemoryStore, RecordStore};

let store = MemoryStore::new(&["id", "name"], Vec::new());
assert_eq!(store.fields().len(), 2);
assert_eq!(store.fields()[0].field_type, FieldType::Text);
assert_eq!(store.columns(), vec!["id".to_string(), "name".to_string()]);
```
