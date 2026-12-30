//! It stands on its own: whoever only wants the SQL takes nothing of CrawRAD with it.

#[test]
fn it_depends_on_its_macros_and_nothing_else() {
    let manifest = include_str!("../Cargo.toml");
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.contains("optional = true"))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        .collect();
    assert_eq!(dependencies, ["fluentsql-macros"]);
}
