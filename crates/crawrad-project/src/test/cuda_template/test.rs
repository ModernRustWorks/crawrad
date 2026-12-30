use super::*;

/// The translation is made by hand (see the manual), so a change in `kernel.cu` could leave
/// it behind. This finds a kernel or an argument that is in one and not in the other.
#[test]
fn the_translation_has_the_kernel_and_the_arguments_of_the_source() {
    let of = |name: &str| {
        let found = SOURCES.iter().find(|(path, _)| path.ends_with(name));
        found.expect("the file").1
    };
    let (source, translated) = (of("kernel.cu"), of("kernel.ptx"));
    let head = source.split("__global__ void ").nth(1).expect("a kernel");
    let (name, rest) = head.split_once('(').expect("arguments");
    let arguments = rest.split(')').next().unwrap_or("").split(',').count();
    assert!(translated.contains(&format!(".visible .entry {name}(")));
    assert!(translated.contains(&format!("{name}_param_{}", arguments - 1)));
    assert!(!translated.contains(&format!("{name}_param_{arguments}")));
}

#[test]
fn the_project_builds_where_there_is_no_cuda() {
    let manifest = crawrad_codegen::dependencias::cargo_toml_at(
        std::path::Path::new("."),
        "app",
        crawrad_codegen::AlvoGerador::Makepad,
        true,
        false,
        &cuda().crates,
    );
    assert!(manifest.contains("\"dynamic-loading\""), "{manifest}");
}
