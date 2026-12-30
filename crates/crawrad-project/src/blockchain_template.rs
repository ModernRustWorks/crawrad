//! The built-in Blockchain template: a working chain to read and to change, with a screen
//! that shows what each rule is for.
//!
//! Its sources are files of `templates/blockchain`, and its form was drawn in the IDE.

use crawrad_codegen::dependencias::Dependencia;

use crate::example_template::Example;
use crate::template_options::{Answers, OptionChoice, TemplateOption};

const WORK_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "light",
        label: "Light: a block in the blink of an eye",
    },
    OptionChoice {
        value: "normal",
        label: "Normal: about a second",
    },
    OptionChoice {
        value: "heavy",
        label: "Heavy: long enough to watch it search",
    },
];

/// Wizard options for the built-in `blockchain` template.
pub(crate) const BLOCKCHAIN_OPTIONS: &[TemplateOption] = &[TemplateOption {
    id: "work",
    label: "Work",
    question: "How hard is it to find a block?",
    teaches: "A block is accepted when its fingerprint begins with enough zero bits, and the only way to find one is to try numbers. Each bit more is twice the work. That work is what makes it so hard to rewrite an old block.",
    choices: WORK_CHOICES,
    default: "normal",
}];

macro_rules! source {
    ($path:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/templates/blockchain/",
            $path
        ))
    };
}

/// The files the person owns, by their path in the project.
const SOURCES: [(&str, &str); 9] = [
    ("src/form_main/chain/mod.rs", source!("chain/mod.rs")),
    ("src/form_main/chain/hash.rs", source!("chain/hash.rs")),
    ("src/form_main/chain/wallet.rs", source!("chain/wallet.rs")),
    ("src/form_main/chain/block.rs", source!("chain/block.rs")),
    ("src/form_main/chain/ledger.rs", source!("chain/ledger.rs")),
    ("src/form_main/lab.rs", source!("lab.rs")),
    ("src/form_main/view.rs", source!("view.rs")),
    ("src/test/chain/test.rs", source!("test/chain.rs")),
    ("src/test/lab/test.rs", source!("test/lab.rs")),
];

const FORM: &str = source!("form_main.crawform");
const FORM_CODE: &str = source!("form_main.rs");

/// The line of `lab.rs` that the answer changes.
const WORK_LINE: &str = "pub const WORK: u32 = 16;";

/// The program, with the work the person asked for.
pub(crate) fn blockchain(answers: &Answers) -> Example {
    let work = match answers.get("work").map(String::as_str) {
        Some("light") => "pub const WORK: u32 = 12;",
        Some("heavy") => "pub const WORK: u32 = 19;",
        _ => WORK_LINE,
    };
    Example {
        form: FORM,
        form_code: FORM_CODE,
        sources: SOURCES
            .map(|(path, source)| (path, source.replace(WORK_LINE, work).into()))
            .to_vec(),
        crates: [
            ("sha2", "0.10"),
            ("ed25519-dalek", "2"),
            ("getrandom", "0.3"),
        ]
        .map(|(name, version)| Dependencia::registro(name, version))
        .to_vec(),
    }
}

#[cfg(test)]
#[path = "test/blockchain_template/test.rs"]
mod tests;
