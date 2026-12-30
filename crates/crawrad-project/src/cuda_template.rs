//! The built-in GPU template: the same picture counted by the processor and by an NVIDIA
//! card, with CUDA, and the time each one took.
//!
//! Its sources are files of `templates/cuda`, and its form was drawn in the IDE.

use crawrad_codegen::dependencias::Dependencia;

use crate::example_template::Example;

macro_rules! source {
    ($path:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/templates/cuda/",
            $path
        ))
    };
}

/// The files the person owns, by their path in the project.
const SOURCES: [(&str, &str); 9] = [
    ("src/form_main/compute/mod.rs", source!("compute/mod.rs")),
    (
        "src/form_main/compute/processor.rs",
        source!("compute/processor.rs"),
    ),
    ("src/form_main/compute/card.rs", source!("compute/card.rs")),
    (
        "src/form_main/compute/kernel.cu",
        source!("compute/kernel.cu"),
    ),
    (
        "src/form_main/compute/kernel.ptx",
        source!("compute/kernel.ptx"),
    ),
    ("src/form_main/lab.rs", source!("lab.rs")),
    ("src/form_main/view.rs", source!("view.rs")),
    ("src/test/compute/test.rs", source!("test/compute.rs")),
    ("src/test/lab/test.rs", source!("test/lab.rs")),
];

/// The program. `cudarc` looks for the libraries of NVIDIA when it runs, so the project
/// builds on a computer that has none.
pub(crate) fn cuda() -> Example {
    Example {
        form: source!("form_main.crawform"),
        form_code: source!("form_main.rs"),
        sources: SOURCES.map(|(path, source)| (path, source.into())).to_vec(),
        crates: vec![
            Dependencia::registro("cudarc", "0.19.10")
                .with_features(&["dynamic-loading", "cuda-13040"]),
            Dependencia::registro("libloading", "0.9"),
        ],
    }
}

#[cfg(test)]
#[path = "test/cuda_template/test.rs"]
mod tests;
