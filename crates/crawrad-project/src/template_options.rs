//! Data-driven options (wizard questions) for built-in project templates.

use std::collections::BTreeMap;

use crawrad_note::note;

/// One selectable value for a [`TemplateOption`].
#[note("template-options-optionchoice")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionChoice {
    pub value: &'static str,
    pub label: &'static str,
}

/// A template question that teaches a concept and shapes generated files.
#[note("template-options-templateoption")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplateOption {
    pub id: &'static str,
    pub label: &'static str,
    pub teaches: &'static str,
    pub choices: &'static [OptionChoice],
    pub default: &'static str,
}

/// Resolved or user-supplied map of template option id to chosen value.
#[note("template-options-answers")]
pub type Answers = BTreeMap<String, String>;

fn join_or(values: &[&str]) -> String {
    match values {
        [] => String::new(),
        [only] => (*only).to_string(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// Validates `given` against `options` and fills missing entries with defaults.
///
/// # Errors
///
/// Returns an error if a template has no options and `given` is non-empty, if
/// an option id is unknown, or if a chosen value is not in `choices`.
#[note("template-options-resolve-answers")]
pub fn resolve_answers(options: &[TemplateOption], given: &Answers) -> Result<Answers, String> {
    if options.is_empty() {
        if given.is_empty() {
            return Ok(Answers::new());
        }
        return Err("this template has no options".to_string());
    }

    let valid_ids: Vec<&str> = options.iter().map(|opt| opt.id).collect();
    for (key, val) in given {
        let Some(opt) = options.iter().find(|opt| opt.id == key) else {
            return Err(format!(
                "`{key}` is not an option of this template — its options are {}",
                valid_ids.join(", ")
            ));
        };
        if !opt.choices.iter().any(|c| c.value == val) {
            let valid_vals: Vec<&str> = opt.choices.iter().map(|c| c.value).collect();
            return Err(format!(
                "`{key}` takes {} — got `{val}`",
                join_or(&valid_vals)
            ));
        }
    }

    let mut resolved = Answers::new();
    for opt in options {
        let chosen = given.get(opt.id).map(String::as_str).unwrap_or(opt.default);
        resolved.insert(opt.id.to_string(), chosen.to_string());
    }
    Ok(resolved)
}

/// Parses an optional JSON value into [`Answers`], expecting a string map.
///
/// # Errors
///
/// Returns an error if `value` is neither `null` nor a JSON object whose
/// values are all strings.
#[note("template-options-answers-from-json")]
pub fn answers_from_json(value: Option<&serde_json::Value>) -> Result<Answers, String> {
    let err_msg = r#"`options` is an object of strings, like {"players":"computer"}"#;
    match value {
        None | Some(serde_json::Value::Null) => Ok(Answers::new()),
        Some(serde_json::Value::Object(map)) => {
            let mut out = Answers::new();
            for (k, v) in map {
                let Some(s) = v.as_str() else {
                    return Err(err_msg.to_string());
                };
                out.insert(k.clone(), s.to_string());
            }
            Ok(out)
        }
        Some(_) => Err(err_msg.to_string()),
    }
}

#[cfg(test)]
#[path = "test/template_options/test.rs"]
mod tests;
