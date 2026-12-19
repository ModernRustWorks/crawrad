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
    pub question: &'static str,
    pub teaches: &'static str,
    pub choices: &'static [OptionChoice],
    pub default: &'static str,
}

/// Interactive step-by-step state for a template's [`TemplateOption`] wizard.
#[note("template-options-wizard")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wizard {
    options: &'static [TemplateOption],
    step: usize,
    answers: Answers,
}

/// Snapshot of the current [`Wizard`] state for rendering the UI.
#[note("template-options-wizardview")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardView {
    pub steps: Vec<(String, String, bool)>,
    pub step_line: String,
    pub question: String,
    pub choices: Vec<(String, bool)>,
    pub teaches: String,
}

/// `(steps, step_line, question, choices, teaches)`, as the wizard view takes it.
pub type WizardParts = (
    Vec<(String, String, bool)>,
    String,
    String,
    Vec<(String, bool)>,
    String,
);

impl WizardView {
    /// The view as the plain tuple the dialog's wizard widget draws.
    #[note("template-options-wizardview-into-parts")]
    pub fn into_parts(self) -> WizardParts {
        (
            self.steps,
            self.step_line,
            self.question,
            self.choices,
            self.teaches,
        )
    }
}

impl Wizard {
    /// Creates a wizard at step 0, resolving `answers` against `options`.
    #[note("template-options-wizard-new")]
    pub fn new(options: &'static [TemplateOption], answers: &Answers) -> Self {
        let mut resolved = Answers::new();
        for opt in options {
            let chosen = answers
                .get(opt.id)
                .map(String::as_str)
                .filter(|val| opt.choices.iter().any(|c| c.value == *val))
                .unwrap_or(opt.default);
            resolved.insert(opt.id.to_string(), chosen.to_string());
        }
        Self {
            options,
            step: 0,
            answers: resolved,
        }
    }

    /// Returns the zero-based index of the current wizard step.
    #[note("template-options-wizard-step")]
    pub fn step(&self) -> usize {
        self.step
    }

    /// Returns whether the wizard is currently on the last step.
    #[note("template-options-wizard-is-last")]
    pub fn is_last(&self) -> bool {
        self.step + 1 >= self.options.len()
    }

    /// Moves the wizard to `step`, ignoring out-of-range indices.
    #[note("template-options-wizard-go")]
    pub fn go(&mut self, step: usize) {
        if step < self.options.len() {
            self.step = step;
        }
    }

    /// Selects `choice` on the current step, ignoring out-of-range indices.
    #[note("template-options-wizard-choose")]
    pub fn choose(&mut self, choice: usize) {
        if let Some(opt) = self.options.get(self.step)
            && let Some(c) = opt.choices.get(choice)
        {
            self.answers.insert(opt.id.to_string(), c.value.to_string());
        }
    }

    /// Advances to the next step, returning `false` on the last step.
    #[note("template-options-wizard-forward")]
    pub fn forward(&mut self) -> bool {
        if self.is_last() {
            false
        } else {
            self.step += 1;
            true
        }
    }

    /// Moves back one step, returning `false` when already on step 0.
    #[note("template-options-wizard-backward")]
    pub fn backward(&mut self) -> bool {
        if self.step == 0 {
            false
        } else {
            self.step -= 1;
            true
        }
    }

    /// Returns the resolved answers map accumulated by the wizard.
    #[note("template-options-wizard-answers")]
    pub fn answers(&self) -> &Answers {
        &self.answers
    }

    /// Builds a [`WizardView`] snapshot for the current step and answers.
    #[note("template-options-wizard-view")]
    pub fn view(&self) -> WizardView {
        let steps = self
            .options
            .iter()
            .enumerate()
            .map(|(i, opt)| {
                let chosen_val = self
                    .answers
                    .get(opt.id)
                    .map(String::as_str)
                    .unwrap_or(opt.default);
                let chosen_label = opt
                    .choices
                    .iter()
                    .find(|c| c.value == chosen_val)
                    .map(|c| c.label)
                    .unwrap_or(chosen_val);
                (
                    format!("{}. {}", i + 1, opt.label),
                    chosen_label.to_string(),
                    i == self.step,
                )
            })
            .collect();

        let Some(cur) = self.options.get(self.step) else {
            return WizardView {
                steps,
                step_line: String::new(),
                question: String::new(),
                choices: Vec::new(),
                teaches: String::new(),
            };
        };

        let chosen_val = self
            .answers
            .get(cur.id)
            .map(String::as_str)
            .unwrap_or(cur.default);
        let choices = cur
            .choices
            .iter()
            .map(|c| (c.label.to_string(), c.value == chosen_val))
            .collect();

        WizardView {
            steps,
            step_line: format!("Step {} of {}", self.step + 1, self.options.len()),
            question: cur.question.to_string(),
            choices,
            teaches: cur.teaches.to_string(),
        }
    }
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
