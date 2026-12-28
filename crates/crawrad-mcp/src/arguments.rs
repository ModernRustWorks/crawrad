//! **An argument no tool takes is refused**, naming those it does take.
//!
//! Left alone it did nothing and said nothing: a position sent under another
//! name put the control at the corner of the form, and the answer said it was
//! added. What a tool takes is what its entry of the catalogue declares, so
//! there is no second list to keep.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

/// What each tool of the catalogue takes, in alphabetical order.
fn taken() -> &'static HashMap<String, Vec<String>> {
    static TAKEN: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    TAKEN.get_or_init(|| {
        crate::tools::build_tools_list()
            .into_iter()
            .map(|tool| {
                let names = tool.input_schema["properties"]
                    .as_object()
                    .map(|names| names.keys().cloned().collect())
                    .unwrap_or_default();
                (tool.name, names)
            })
            .collect()
    })
}

/// Why this call is refused, when it carries an argument the tool does not
/// take. A tool the catalogue does not have is somebody else's to judge.
#[must_use]
pub fn refusal(name: &str, args: &Value) -> Option<String> {
    let known = taken().get(name)?;
    let wrong: Vec<&str> = args
        .as_object()?
        .keys()
        .filter(|key| !known.contains(key))
        .map(String::as_str)
        .collect();
    if wrong.is_empty() {
        return None;
    }
    let wrong = wrong.join("', '");
    let takes = if known.is_empty() {
        "It takes none".to_string()
    } else {
        format!("It takes: {}", known.join(", "))
    };
    Some(format!(
        "`{name}` does not take '{wrong}'. {takes}. Nothing was done."
    ))
}

#[cfg(test)]
#[path = "test/arguments/test.rs"]
mod tests;
