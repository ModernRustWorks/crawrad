//! The field contract reaching a store: `fields()` as the one schema seam,
//! and `portadb`'s in-process type mapping into it.

use crate::adapter::store::{MemoryStore, RecordStore};
use crawrad_ir::field::FieldType;

#[test]
fn fields_drives_columns_through_the_default_implementation() {
    let store = MemoryStore::new(&["id", "name"], Vec::new());

    let fields = store.fields();
    assert_eq!(fields.len(), 2);
    assert_eq!(fields[0].name, "id");
    assert_eq!(fields[0].field_type, FieldType::Text);

    // columns() is no longer implemented anywhere: it is derived here.
    assert_eq!(
        store.columns(),
        fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>(),
        "columns() must be the names of fields(), with no parallel path"
    );
}

#[cfg(feature = "portadb")]
#[test]
fn the_portadb_mapping_is_total_and_never_calls_a_float_a_decimal() {
    use crate::adapter::portadb_bridge::field_type_from_portadb;
    use portadb::DataType;

    // Exhaustive by construction: a new portadb DataType breaks
    // from_portadb's own match, so totality is enforced by the compiler
    // rather than by this list.
    assert_eq!(
        field_type_from_portadb(DataType::Integer),
        FieldType::Integer
    );
    assert_eq!(field_type_from_portadb(DataType::Real), FieldType::Float);
    assert_eq!(field_type_from_portadb(DataType::Text), FieldType::Text);
    assert_eq!(field_type_from_portadb(DataType::Blob), FieldType::Bytes);
    assert_eq!(
        field_type_from_portadb(DataType::Boolean),
        FieldType::Boolean
    );

    // Money is why: a SQLite REAL is an f64 and must not pose as exact.
    assert_ne!(field_type_from_portadb(DataType::Real), FieldType::Decimal);
    for field_type in FieldType::ALL {
        if !field_type.has_probe_source() {
            continue;
        }
        assert!(
            [
                DataType::Integer,
                DataType::Real,
                DataType::Text,
                DataType::Blob,
                DataType::Boolean
            ]
            .into_iter()
            .any(|dt| field_type_from_portadb(dt) == field_type),
            "{field_type} claims a backend source but nothing maps to it"
        );
    }
}
