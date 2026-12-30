//! # `crawrad-binding` — Unified Data Binding Engine for CrawRAD
//!
//! Implements the foundational data binding architecture established in [ADR 0041]
//! and [ADR 0036].
//!
//! ## Core Architecture
//!
//! 1. **Single Visual Family**: Visual UI controls (`Edit`, `CheckBox`, `ComboBox`, `Grid`)
//!    are completely decoupled from physical database access. There are no duplicate `DB*` controls.
//! 2. **Four Canonical Modes**:
//!    - `OneWay`: Source -> Target (Read-only UI)
//!    - `TwoWay`: Source <-> Target (Bidirectional UI sync)
//!    - `OneWayToSource`: Target -> Source (Form dispatch)
//!    - `OneTime`: Source -> Target (One-time load)
//! 3. **Scalar vs Collection**:
//!    - `ScalarBinding`: atomic properties (`Edit.text` <-> `customer.name`)
//!    - `CollectionBinding`: tabular datasets with cursor navigation, selection, and
//!      virtual GPU window slicing (`offset..offset + limit`).
//! 4. **Adapters**:
//!    - `ModelAdapter`: bidirectional property projection for business structs and REST APIs.
//!    - `DatasetAdapter`: relational datasets with classic `Browse/Edit/Insert` lifecycle.
//!    - `PortaDbBridge`: seamless connection to the `portadb` database framework.
//!

#![forbid(unsafe_code)]

pub mod adapter;
pub mod collection;
pub mod converter;
pub mod mode;
pub mod observable;
pub mod rows;
pub mod scalar;
pub mod typed_field;

#[cfg(feature = "portadb")]
pub use adapter::PortaDbBridge;
pub use adapter::{
    DataRecord, DatasetAdapter, DatasetState, MemoryStore, ModelAdapter, RecordStore,
};
pub use collection::{CollectionBinding, CollectionChange};
pub use converter::{ClosureConverter, DisplayFromStrConverter, IdentityConverter, ValueConverter};
// The field contract lives in `crawrad-ir`, the floor designer, codegen and
// runtime all share; re-exported here so a dataset's callers need one import.
#[cfg(feature = "portadb")]
pub use adapter::portadb_bridge::field_type_from_portadb;
pub use crawrad_ir::field::{FieldDescriptor, FieldDisplay, FieldType, FieldValue};
pub use mode::BindingMode;
pub use observable::{Observable, SubscriptionId};
pub use rows::{ChartFollow, DatasetRows, GridFollow, Records};
pub use scalar::ScalarBinding;
pub use typed_field::TypedField;

#[cfg(test)]
#[path = "test/field/test.rs"]
mod field_test;

#[cfg(test)]
#[path = "test/rows/test.rs"]
mod rows_test;
