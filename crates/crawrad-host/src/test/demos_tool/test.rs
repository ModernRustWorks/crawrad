use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("crawrad_demos_tool_{name}_{}", std::process::id());
        let at = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("folder");
        Self(at)
    }

    /// The demos of a time before, on the disk: one project and the list with it.
    fn with_demos(name: &str) -> (Self, PathBuf) {
        let root = Self::new(name);
        let cache = root.0.join("v1.0");
        std::fs::create_dir_all(cache.join("games/pong")).expect("folder");
        std::fs::write(cache.join("games/pong/Cargo.toml"), "[workspace]\n").expect("project");
        let list = "version = 1\n[[demo]]\nid = \"pong\"\nname = \"Pong\"\ngroup = \"Games\"\n\
                    summary = \"A small game\"\nabout = \"Scenes.\"\nfolder = \"games/pong\"\n\
                    picture = \"games/pong/pong.jpg\"\n";
        std::fs::write(cache.join("demos.toml"), list).expect("list");
        (root, cache)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An address nothing answers at: what these tests need is on the disk already.
const NOWHERE: &str = "file:///crawrad/no/such/repository";

fn ask(cache: &Path, name: &str, args: Value) -> Result<Value, String> {
    run_from(cache, NOWHERE, "v1.0", name, &args).expect("one of the tools")
}

#[test]
fn every_listed_tool_is_answered_and_nothing_else_is() {
    let (_root, cache) = Folder::with_demos("dispatch");
    for name in TOOLS {
        assert!(run_from(&cache, NOWHERE, "v1.0", name, &json!({})).is_some());
    }
    assert!(run_from(&cache, NOWHERE, "v1.0", "demos.burn", &json!({})).is_none());
    assert!(run("1.0.0", "templates.list", &json!({})).is_none());
}

#[test]
fn a_demo_of_the_list_becomes_a_project() {
    let (root, cache) = Folder::with_demos("copy");
    let listed = ask(&cache, "demos.list", json!({})).expect("with no network");
    let demo = &listed["demos"][0];
    assert_eq!(
        (&demo["id"], &listed["newest"]),
        (&json!("pong"), &json!(false))
    );
    let source = demo["source"].as_str().unwrap_or_default();
    assert!(
        source.ends_with("crawrad-demos/tree/main/games/pong"),
        "{source}"
    );

    let into = root.0.join("mine");
    let args = json!({ "id": "pong", "folder": into });
    let done = ask(&cache, "demos.copy", args.clone()).expect("copied");
    assert!(done["said"].as_str().unwrap().contains("project.open"));
    assert!(into.join("Cargo.toml").is_file());

    let why = ask(&cache, "demos.copy", args).unwrap_err();
    assert!(why.contains("already has something"), "{why}");
}

#[test]
fn what_cannot_be_done_says_why() {
    let (root, cache) = Folder::with_demos("refused");
    let refused = |args: Value, why: &str| {
        let said = ask(&cache, "demos.copy", args).expect_err(why);
        assert!(said.contains(why), "{said}");
    };
    refused(json!({ "folder": root.0 }), "`id` is required");
    refused(json!({ "id": "pong" }), "`folder` is required");
    refused(json!({ "id": "pong", "folder": "mine" }), "whole path");
    refused(
        json!({ "id": "chess", "folder": root.0 }),
        "There are: pong",
    );

    // Asked for the newest with no network: it says so, and the ones of before stay
    let why = ask(&cache, "demos.list", json!({ "refresh": true })).unwrap_err();
    assert!(why.contains("git clone failed"), "{why}");
    assert!(ask(&cache, "demos.list", json!({})).is_ok());
}
