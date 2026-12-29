//! **A dataset with persistent fields gets a type of its own** (#126 stage 2):
//! `dst1.name` is a real member, so rust-analyzer lists the fields when
//! `dst1.` is typed, and each one reads its value in its own type.
//!
//! The type holds the dataset component and one
//! `crawrad_binding::TypedField` per field, and derefs to the component, so
//! `dst1.sql` and every other use of the component keep working. The fields
//! come from the form -- the owner's decision on link 5 -- never from the
//! database: generation runs without one.
//!
//! Each member is named by its `Field` component, the name the Inspector
//! shows: a target emits the name the user wrote and never translates one
//! (the owner's rule, held by `no_target_converts_the_case_of_a_name`).

use crawrad_ir::field::{FieldDescriptor, FieldDisplay, FieldType, RESERVED_FIELD_NAMES};
use crawrad_ir::{Document, Node};

use crate::{Erro, identificador};

/// The type's name for the dataset member `field`: `dst1` -> `Dst1Fields`,
/// derived the way the form's own type is.
pub fn type_name(field: &str) -> String {
    format!("{}Fields", crate::tipo_do_form(field))
}

fn type_path(t: FieldType) -> &'static str {
    match t {
        FieldType::Text => "Text",
        FieldType::Memo => "Memo",
        FieldType::Integer => "Integer",
        FieldType::Float => "Float",
        FieldType::Decimal => "Decimal",
        FieldType::Boolean => "Boolean",
        FieldType::Date => "Date",
        FieldType::Time => "Time",
        FieldType::Timestamp => "Timestamp",
        FieldType::Bytes => "Bytes",
    }
}

/// The dataset's persistent fields as members: `(member, field)`, none when
/// it keeps no field.
///
/// # Errors
///
/// A field component's name is not an identifier, or is one the dataset
/// type already answers to.
pub fn fields_of(doc: &Document, node: &Node) -> Result<Vec<(String, FieldDescriptor)>, Erro> {
    if node.class != "Dataset" {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for (name, field) in FieldDescriptor::of_dataset_named(doc, node) {
        let member = identificador(&name)?;
        if RESERVED_FIELD_NAMES.contains(&member.as_str()) {
            return Err(Erro::Message(format!(
                "the field `{member}` of `{}` takes a name the dataset itself uses: rename it in the Inspector",
                node.name()
            )));
        }
        out.push((member, field));
    }
    Ok(out)
}

/// The type for the dataset member `field` over `inner` (the component's
/// type), with one typed member per field, its constructor, `attach`, and
/// the `Deref` to the component.
pub fn type_code(
    field: &str,
    inner: &str,
    fields: &[(String, FieldDescriptor)],
    displays: &[FieldDisplay],
) -> String {
    let name = type_name(field);
    let members: String = fields
        .iter()
        .map(|(m, _)| format!("    pub {m}: crawrad_binding::TypedField,\n"))
        .collect();
    let built: String = fields
        .iter()
        .enumerate()
        .map(|(i, (m, f))| {
            let shown = displays.get(i).map(display_code).unwrap_or_default();
            format!(
                "            {m}: crawrad_binding::TypedField::new({:?}, crawrad_binding::FieldType::{}, {}){shown},\n",
                f.name,
                type_path(f.field_type),
                f.nullable
            )
        })
        .collect();
    let attached: String = fields
        .iter()
        .map(|(m, _)| format!("        self.{m}.attach(adapter);\n"))
        .collect();
    format!(
        "/// `{field}` with its persistent fields, typed: `{field}.<field>` reads the\n\
         /// current record in the field's own type.\n\
         #[derive(Debug, Clone)]\n\
         pub struct {name} {{\n\
         \x20   pub dataset: {inner},\n\
         {members}\
         \x20   adapter: Option<crawrad_binding::DatasetAdapter>,\n\
         }}\n\
         \n\
         impl {name} {{\n\
         \x20   pub fn new(dataset: {inner}) -> Self {{\n\
         \x20       Self {{\n\
         \x20           dataset,\n\
         {built}\
         \x20           adapter: None,\n\
         \x20       }}\n\
         \x20   }}\n\
         \n\
         \x20   /// Follows the dataset's current record, once it is open.\n\
         \x20   pub fn attach(&mut self, adapter: &crawrad_binding::DatasetAdapter) {{\n\
         {attached}\
         \x20       self.adapter = Some(adapter.clone());\n\
         \x20   }}\n\
         \n\
         \x20   /// Every record the dataset shows, as `row[\"column\"]` texts.\n\
         \x20   pub fn rows(&self) -> Vec<crawrad_binding::DataRecord> {{\n\
         \x20       let rows = self.adapter.as_ref().map(|adapter| adapter.collection());\n\
         \x20       rows.map(|rows| rows.window(0, rows.len())).unwrap_or_default()\n\
         \x20   }}\n\
         \n\
         \x20   /// Whether its record is only read, edited or inserted.\n\
         \x20   pub fn state(&self) -> crawrad_binding::DatasetState {{\n\
         \x20       let state = self.adapter.as_ref().map(|adapter| adapter.state().get());\n\
         \x20       state.unwrap_or_default()\n\
         \x20   }}\n\
         }}\n\
         \n\
         impl std::ops::Deref for {name} {{\n\
         \x20   type Target = {inner};\n\
         \x20   fn deref(&self) -> &Self::Target {{\n\
         \x20       &self.dataset\n\
         \x20   }}\n\
         }}\n\
         \n\
         impl std::ops::DerefMut for {name} {{\n\
         \x20   fn deref_mut(&mut self) -> &mut Self::Target {{\n\
         \x20       &mut self.dataset\n\
         \x20   }}\n\
         }}\n\n"
    )
}

/// How each of `fields` shows itself, in the same order: the defaults for a
/// field the dataset does not keep.
pub fn displays_of(
    doc: &Document,
    dataset: &Node,
    fields: &[(String, FieldDescriptor)],
) -> Vec<FieldDisplay> {
    fields
        .iter()
        .map(|(_, f)| {
            FieldDisplay::of_column(doc, dataset, &f.name)
                .map(|(_, shown)| shown)
                .unwrap_or_default()
        })
        .collect()
}

/// `.with_display(..)` for a field that does not show itself the default
/// way; nothing for one that does, so a plain field reads as before.
fn display_code(d: &FieldDisplay) -> String {
    if *d == FieldDisplay::default() {
        return String::new();
    }
    format!(
        ".with_display(crawrad_binding::FieldDisplay {{ label: {:?}.into(), display_format: {:?}.into(), edit_mask: {:?}.into(), hidden: {}, read_only: {} }})",
        d.label, d.display_format, d.edit_mask, d.hidden, d.read_only
    )
}
