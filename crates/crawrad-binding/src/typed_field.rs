//! **A dataset's persistent field, typed** (#126 stage 2): what the generator
//! emits as `dst1.name`, so the field is a real member rust-analyzer lists
//! when `dst1.` is typed, and its value comes back in its own type.
//!
//! The transport underneath stays the adapter's `Observable<String>` for the
//! current record; this type reads it through the field's [`FieldType`] and
//! writes it back the same way. Until the dataset opens there is nothing to
//! read, and the value is `Null`.

use crate::adapter::dataset::{DatasetAdapter, Refusals};
use crate::observable::Observable;
use crawrad_ir::field::{FieldDescriptor, FieldDisplay, FieldType, FieldValue};

/// One persistent field of a dataset.
#[derive(Debug, Clone)]
pub struct TypedField {
    descriptor: FieldDescriptor,
    display: FieldDisplay,
    value: Option<Observable<String>>,
    refused: Refusals,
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
            display: FieldDisplay::default(),
            value: None,
            refused: Refusals::default(),
        }
    }

    /// The field as the form shows it (#126 stage 4): its label, display
    /// format, mask, and whether it is read-only.
    pub fn with_display(mut self, display: FieldDisplay) -> Self {
        self.display = display;
        self
    }

    /// The title a column or a label shows: the DisplayLabel, or the name.
    pub fn label(&self) -> &str {
        if self.display.label.is_empty() {
            &self.descriptor.name
        } else {
            &self.display.label
        }
    }

    /// Whether every write through the field is refused.
    pub fn is_read_only(&self) -> bool {
        self.display.read_only
    }

    /// The current record's text through the DisplayFormat: what a grid or
    /// a label shows, never what is written back.
    pub fn display_text(&self) -> String {
        self.display.shown(&self.text())
    }

    /// What the field is: its name, type and whether it admits null.
    pub fn descriptor(&self) -> &FieldDescriptor {
        &self.descriptor
    }

    /// Follows the dataset's current record: from now on the field reads and
    /// writes that record's value.
    pub fn attach(&mut self, adapter: &DatasetAdapter) {
        self.value = Some(adapter.field_or_create(&self.descriptor.name));
        self.refused = adapter.refusals();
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
        match self.descriptor.parse(text) {
            Ok(value) => self.set(&value),
            Err(why) => Err(self.refuse(why)),
        }
    }

    /// Why the text a control holds for this field was not kept, if it was
    /// not: what a program writes beside the control. The record cannot be
    /// saved while there is one; saving and cancelling clear it.
    pub fn error(&self) -> Option<String> {
        self.refused.why(&self.descriptor.name)
    }

    /// Refuses what a control holds for this field, for the reason `why`,
    /// which it gives back.
    pub fn refuse(&self, why: String) -> String {
        self.refused.set(&self.descriptor.name, Some(why.clone()));
        why
    }

    /// Writes `value` into the current record.
    ///
    /// # Errors
    ///
    /// The dataset is not open, or `value` is not of the field's type.
    pub fn set(&self, value: &FieldValue) -> Result<(), String> {
        if self.display.read_only {
            return Err(format!("field `{}` is read-only", self.descriptor.name));
        }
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
        self.refused.set(&self.descriptor.name, None);
        obs.set(value.to_transport_string());
        // The table itself may refuse it
        self.error().map_or(Ok(()), Err)
    }
}

#[cfg(test)]
#[path = "test/typed_field/test.rs"]
mod tests;
