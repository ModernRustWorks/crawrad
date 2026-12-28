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

    /// What `component.add` takes for a component drawn on the form.
    pub fn placing(place: crawrad_designer::Placing) -> Self {
        let number = |v: f32| Value::Float(v.into());
        let args = Self::text("class", place.class)
            .and("parent", Value::Str(place.parent))
            .and("x", number(place.at.0))
            .and("y", number(place.at.1));
        match place.size {
            Some((w, h)) => args.and("w", number(w)).and("h", number(h)),
            None => args,
        }
    }

    /// What `component.set_property` takes to bring a page of `control` to the front.
    pub fn open_page(control: String, page: usize) -> Self {
        Self::texts("nodes", [control])
            .and("key", Value::Str("active_page".into()))
            .and("value", Value::Int(page as i64))
            .and("label", Value::Str("Change page".into()))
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
