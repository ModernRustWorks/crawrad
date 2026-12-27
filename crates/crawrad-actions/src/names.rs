//! A component may be told by its name wherever an action asks for one.

use crawrad_ir::{Document, Value};

use crate::Args;

/// The arguments that say a component, in every action that has them.
const COMPONENTS: [&str; 4] = ["node", "nodes", "parent", "control"];

impl Args {
    /// The same arguments, with each component told by its name told by its id, which is
    /// what the document knows it by. What is already an id, or is of no component, stays:
    /// the action answers for it.
    pub fn by_id(mut self, form: Option<&Document>) -> Self {
        let Some(form) = form else {
            return self;
        };
        for key in COMPONENTS {
            match self.values.get_mut(key) {
                Some(Value::Str(one)) => to_id(form, one),
                Some(Value::List(all)) => {
                    for one in all {
                        if let Value::Str(one) = one {
                            to_id(form, one);
                        }
                    }
                }
                _ => {}
            }
        }
        self
    }
}

fn to_id(form: &Document, told: &mut String) {
    if form.node(told).is_none()
        && let Some(node) = form.node_by_name(told)
    {
        *told = node.id.clone();
    }
}

#[cfg(test)]
#[path = "test/names/test.rs"]
mod tests;
