//! **A component that inherits from a native class is generated as that class.**
//!
//! The generators recognise a control by its class name, in dozens of places.
//! A `PriceEdit` that inherits from `SpinEdit` has a name none of them knows,
//! so each place that did not ask for the effective class skipped it and the
//! app did not compile (#425). The document is translated once, on the way in:
//! every heir's node takes its base's class, and [`own_desc`] still answers
//! which component it is, for the few places that name its own type.

use crawrad_ir::{Document, Node, NodeId};
use crawrad_registry::{ComponentDesc, Registry};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;

std::thread_local! {
    /// The heirs' own classes, while a form is being generated.
    static HEIRS: RefCell<BTreeMap<NodeId, String>> = const { RefCell::new(BTreeMap::new()) };
}

/// `doc` with every inheriting component under its base's class.
///
/// A document without one comes back as it is, without a copy.
pub fn as_bases<'a>(doc: &'a Document, reg: &Registry) -> Cow<'a, Document> {
    let mut out = Cow::Borrowed(doc);
    for (id, node) in &doc.nodes {
        if let Some(base) = reg.get(&node.class).and_then(|d| d.inherits)
            && let Some(heir) = out.to_mut().nodes.get_mut(id)
        {
            heir.class = base.to_string();
        }
    }
    out
}

/// One form and the forms it inherits, translated by [`as_bases`]. While it
/// lives, [`own_desc`] knows the heirs.
pub(crate) struct Translated<'a> {
    pub doc: Cow<'a, Document>,
    pub bases: Vec<Document>,
    outer: BTreeMap<NodeId, String>,
}

impl<'a> Translated<'a> {
    pub fn new(doc: &'a Document, bases: &[Document], reg: &Registry) -> Self {
        let heirs = bases
            .iter()
            .chain([doc])
            .flat_map(|d| &d.nodes)
            .filter(|(_, n)| reg.get(&n.class).is_some_and(|d| d.inherits.is_some()))
            .map(|(id, n)| (id.clone(), n.class.clone()))
            .collect();
        Self {
            doc: as_bases(doc, reg),
            bases: bases
                .iter()
                .map(|b| as_bases(b, reg).into_owned())
                .collect(),
            outer: HEIRS.replace(heirs),
        }
    }
}

impl Drop for Translated<'_> {
    fn drop(&mut self) {
        HEIRS.set(std::mem::take(&mut self.outer));
    }
}

/// The inheriting component `node` really is, or `None` for any other node.
pub(crate) fn own_desc<'a>(reg: &'a Registry, node: &Node) -> Option<&'a ComponentDesc> {
    let heir = |class: &str| reg.get(class).filter(|d| d.inherits.is_some());
    heir(&node.class)
        .or_else(|| HEIRS.with_borrow(|known| known.get(&node.id).and_then(|class| heir(class))))
}

#[cfg(test)]
#[path = "test/heirs/test.rs"]
mod tests;
