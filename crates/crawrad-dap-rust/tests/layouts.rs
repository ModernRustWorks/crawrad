//! The types of a program just built by cargo are read, wherever its linker leaves
//! them: in the program (Linux), in a PDB (Windows) or in the object files (macOS).

use std::process::Command;

use crawrad_dap_rust::layout;

#[test]
fn the_types_of_a_program_built_by_cargo_are_read() {
    let dir = std::env::temp_dir().join(format!("crawrad-layouts-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.rs"),
        "struct Person { name: String, age: u32 }\nfn main() {\n    \
         let p = Person { name: String::from(\"Ana\"), age: 30 };\n    \
         println!(\"{} {}\", p.name, p.age);\n}\n",
    )
    .unwrap();
    let built = Command::new("cargo")
        .arg("build")
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("CARGO_PROFILE_DEV_DEBUG", "full")
        .env_remove("RUSTFLAGS")
        .status()
        .expect("cargo runs");
    assert!(built.success(), "the probe program must build");
    let program = dir.join(format!(
        "target/debug/probe{}",
        std::env::consts::EXE_SUFFIX
    ));
    let index = crawrad_dap_rust::load_layouts(&program).expect("the types are read");
    let (person, _) = index.by_name("probe::Person").expect("its own type");
    let (at, ty) = index
        .member_path(person, &["name"])
        .expect("the member's type is found in the same file");
    assert!(at < 32, "inside the struct: {at}");
    assert_eq!(index.get(ty).name, "alloc::string::String");
    assert_eq!(index.get(ty).size, 24);
    // A newer Rust that moves them makes this fail before a person sees it
    let at = layout::VEC_PTR.iter().find_map(|way| {
        let way = layout::at(way, layout::STRING_VEC);
        index.member_path(ty, &layout::members(&way))
    });
    let (at, _) = at.expect("the way to the letters of a String is known");
    assert!(at < 24, "inside the String: {at}");
    let _ = std::fs::remove_dir_all(dir);
}
