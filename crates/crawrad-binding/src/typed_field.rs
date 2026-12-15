//! **A dataset's persistent field, typed** (#126 stage 2): what the generator
//! emits as `dst1.name`, so the field is a real member rust-analyzer lists
//! when `dst1.` is typed, and its value comes back in its own type.
//!
//! The transport underneath stays the adapter's `Observable<String>` for the
//! current record; this type reads it through the field's [`FieldType`] and
//! writes it back the same way. Until the dataset opens there is nothing to
//! read, and the value is `Null`.

use crate::adapter::dataset::DatasetAdapter;
use crate::observable::Observable;
use crawrad_ir::field::{FieldDescriptor, FieldType, FieldValue};

/// One persistent field of a dataset.
#[derive(Debug, Clone)]
pub struct TypedField {
    descriptor: FieldDescriptor,
    value: Option<Observable<String>>,
}

impl TypedField {
    /// The field `name` of type `field_type`; `nullable` as the form keeps it.
    pub fn new(name: &str, field_type: FieldType, nullable: bool) -> Self {
        let descriptor = FieldDescriptor::new(name, field_type);
        let descriptor = if nullable {
            descriptor
        } else {
            descriptor.not_null()
        };
        TypedField {
            descriptor,
            value: None,
        }
    }

    /// What the field is: its name, type and whether it admits null.
    pub fn descriptor(&self) -> &FieldDescriptor {
        &self.descriptor
    }

    /// Follows the dataset's current record: from now on the field reads and
    /// writes that record's value.
    pub fn attach(&mut self, adapter: &DatasetAdapter) {
        self.value = Some(adapter.field_or_create(&self.descriptor.name));
    }

    /// The current record's value, typed; `Null` before the dataset opens.
    ///
    /// # Errors
    ///
    /// The stored text does not read as the field's type -- a column the
    /// form calls `integer` holding `abc`.
    pub fn value(&self) -> Result<FieldValue, String> {
        match &self.value {
            Some(obs) => self.descriptor.parse(&obs.get()),
            None => Ok(FieldValue::Null),
        }
    }

    /// The current record's value as the text the dataset carries.
    pub fn text(&self) -> String {
        self.value.as_ref().map(Observable::get).unwrap_or_default()
    }

    /// Writes `text` into the current record, if it reads as the field's
    /// type -- what a bound control types, checked before it is kept.
    ///
    /// # Errors
    ///
    /// The dataset is not open, or `text` is not a value of the field's type.
    pub fn set_text(&self, text: &str) -> Result<(), String> {
        let value = self.descriptor.parse(text)?;
        self.set(&value)
    }

    /// Writes `value` into the current record.
    ///
    /// # Errors
    ///
    /// The dataset is not open, or `value` is not of the field's type.
    pub fn set(&self, value: &FieldValue) -> Result<(), String> {
        let Some(obs) = &self.value else {
            return Err(format!(
                "field `{}`: the dataset is not open",
                self.descriptor.name
            ));
        };
        if let Some(kind) = value.field_type()
            && kind != self.descriptor.field_type
        {
            return Err(format!(
                "field `{}` is {}, not {kind}",
                self.descriptor.name, self.descriptor.field_type
            ));
        }
        obs.set(value.to_transport_string());
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/typed_field/test.rs"]
mod tests;
