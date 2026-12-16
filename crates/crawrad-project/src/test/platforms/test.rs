//! **The gates over the platform families a project declares** (#182).

use std::path::Path;

use crate::build_settings::TargetPlatform;
use crate::platforms::{
    PlatformFamily, PlatformFamilyTargets as _, families_of_member, is_multi_platform_member,
    manifest_block, of_target,
};

/// Writes a `Cargo.toml` carrying `block` and answers what the reader makes of it.
fn families_from(block: &str) -> Vec<PlatformFamily> {
    let dir = std::env::temp_dir().join(format!(
        "crawrad-platforms-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"p\"\nversion = \"0.1.0\"\n{block}"),
    )
    .expect("write the manifest");
    let out = families_of_member(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// **A project created by 0.1.4 keeps working.** The Web App template wrote
/// the single word `platform = "web"` long before this issue, and those
/// projects are on disk.
#[test]
fn the_single_word_a_web_app_already_writes_is_still_read() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatform = \"web\"\n"),
        vec![PlatformFamily::Web]
    );
}

/// The list is the shape a multi-platform project writes, and the order it
/// declares is the order the IDE will offer.
#[test]
fn the_list_is_read_in_the_order_it_was_written() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"desktop\", \"web\"]\n"),
        vec![PlatformFamily::Desktop, PlatformFamily::Web]
    );
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"web\", \"desktop\"]\n"),
        vec![PlatformFamily::Web, PlatformFamily::Desktop]
    );
}

/// Every other template says nothing, and every other template is a desktop
/// app. A project with no marker has to open as one.
#[test]
fn a_project_that_says_nothing_is_a_desktop_project() {
    assert_eq!(
        families_from(""),
        vec![PlatformFamily::Desktop],
        "a manifest with no crawrad block"
    );
    assert_eq!(
        families_of_member(Path::new("this-folder-does-not-exist")),
        vec![PlatformFamily::Desktop],
        "a folder with no manifest at all"
    );
}

/// **A word this IDE does not know is dropped, not guessed.** A project
/// written by a newer CrawRAD must not be silently read as something else --
/// but it still has to open, so what is left is the desktop.
#[test]
fn a_platform_this_version_does_not_know_is_dropped() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"desktop\", \"holodeck\"]\n"),
        vec![PlatformFamily::Desktop]
    );
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"holodeck\"]\n"),
        vec![PlatformFamily::Desktop],
        "nothing left means desktop, never an empty list"
    );
}

/// A family written twice is still one choice in the Run menu.
#[test]
fn the_same_family_twice_is_one_family() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"web\", \"web\"]\n"),
        vec![PlatformFamily::Web]
    );
}

/// Asking is what makes this type different, so the question has to be a
/// property of the project and not of the template that made it.
#[test]
fn only_more_than_one_family_makes_the_ide_ask() {
    let dir = std::env::temp_dir().join(format!("crawrad-platforms-ask-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    for (block, asks) in [
        (
            "[package.metadata.crawrad]\nplatforms = [\"desktop\"]\n",
            false,
        ),
        ("[package.metadata.crawrad]\nplatform = \"web\"\n", false),
        ("", false),
        (
            "[package.metadata.crawrad]\nplatforms = [\"desktop\", \"web\"]\n",
            true,
        ),
    ] {
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"p\"\nversion = \"0.1.0\"\n{block}"),
        )
        .expect("write the manifest");
        assert_eq!(
            is_multi_platform_member(&dir),
            asks,
            "wrong answer for:\n{block}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the generator writes has to be what the reader reads. This is the
/// round trip, and it is the only thing keeping the two from drifting.
#[test]
fn what_the_generator_writes_is_what_the_reader_reads() {
    for families in [
        vec![PlatformFamily::Desktop],
        vec![PlatformFamily::Web],
        vec![PlatformFamily::Desktop, PlatformFamily::Web],
        vec![
            PlatformFamily::Desktop,
            PlatformFamily::Web,
            PlatformFamily::Mobile,
        ],
    ] {
        assert_eq!(
            families_from(&manifest_block(&families)),
            families,
            "the block the generator writes did not read back"
        );
    }
}

/// A family covers targets, and every target belongs to exactly one family --
/// otherwise the Run question and the Build screen would disagree about what
/// the user picked.
#[test]
fn every_build_target_belongs_to_exactly_one_family() {
    for target in TargetPlatform::ALL {
        let owners: Vec<_> = PlatformFamily::ALL
            .iter()
            .filter(|f| f.targets().contains(target))
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "{target:?} is claimed by {} families: {owners:?}",
            owners.len()
        );
        assert_eq!(
            of_target(*target),
            *owners[0],
            "{target:?}: `of_target` disagrees with `targets()`"
        );
    }
}

/// The key is persisted data: a project on disk names its platforms with
/// these words, so renaming one silently changes what an old project means.
#[test]
fn the_persisted_words_are_the_ones_on_disk() {
    assert_eq!(PlatformFamily::Desktop.key(), "desktop");
    assert_eq!(PlatformFamily::Web.key(), "web");
    assert_eq!(PlatformFamily::Mobile.key(), "mobile");
    for family in PlatformFamily::ALL {
        assert_eq!(PlatformFamily::from_key(family.key()), Some(*family));
    }
    assert_eq!(PlatformFamily::from_key("Desktop"), None, "case matters");
}

/// **The generated build script has to ask about the TARGET.**
///
/// Measured on 07/12/2026 (#182): with `#[cfg(target_os = "windows")]` -- which
/// in a build script describes the machine doing the building -- a generated
/// project compiled its Windows resource into a WebAssembly build and the link
/// died with `rust-lld: error: unknown file type: app.lib`. The project could
/// not leave Windows, and nothing explained why.
///
/// `gate_multi_platform_builds_both` proves the same thing by linking, and
/// takes minutes. This one takes microseconds and names the trap, so whoever
/// "simplifies" the guard back reads the reason here first.
#[test]
fn the_generated_build_script_asks_about_the_target_not_the_host() {
    let script = crate::project_template::APP_BUILD_RS;
    assert!(
        script.contains("CARGO_CFG_TARGET_OS"),
        "the generated build.rs no longer asks which target is being built:\n{script}"
    );
    assert!(
        !script.contains("cfg(target_os") && !script.contains("cfg!(target_os"),
        "the generated build.rs is guarded by `cfg(target_os ..)` again. In a \
         build script that is the HOST: on Windows it is always true, and a \
         WebAssembly or Linux build gets a Windows resource it cannot link.\n{script}"
    );
}

// --- The answer, remembered -------------------------------------------------

/// Writes a project folder declaring `block` and gives its path back.
fn project_with(nome: &str, block: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-choice-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the project folder");
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"p\"\nversion = \"0.1.0\"\n{block}"),
    )
    .expect("write the manifest");
    dir
}

const BOTH: &str = "[package.metadata.crawrad]\nplatforms = [\"desktop\", \"web\"]\n";

/// Nobody has answered yet, so the project builds for what it declared first.
#[test]
fn with_no_answer_yet_the_first_family_is_the_one() {
    use crate::platforms::chosen_family;

    let dir = project_with("none", BOTH);
    assert_eq!(chosen_family(&dir), PlatformFamily::Desktop);
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The last answer is the default**, which is the whole point of writing it
/// inside the project instead of holding it in the session.
#[test]
fn the_answer_is_what_the_next_run_uses() {
    use crate::platforms::{chosen_family, remember_family};

    let dir = project_with("remember", BOTH);
    remember_family(&dir, PlatformFamily::Web).expect("the project declares the browser");
    assert_eq!(chosen_family(&dir), PlatformFamily::Web);
    remember_family(&dir, PlatformFamily::Desktop).expect("and the desktop");
    assert_eq!(chosen_family(&dir), PlatformFamily::Desktop);
    let _ = std::fs::remove_dir_all(&dir);
}

/// **An answer must not outlive its question.** A project can stop building
/// for the browser; the choice written when it still did would otherwise send
/// Run down a path the project no longer has.
#[test]
fn an_answer_the_project_no_longer_declares_is_dropped() {
    use crate::platforms::{chosen_family, remember_family};

    let dir = project_with("stale", BOTH);
    remember_family(&dir, PlatformFamily::Web).expect("the project declares the browser");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n[package.metadata.crawrad]\nplatforms = [\"desktop\"]\n",
    )
    .expect("the project drops the browser");
    assert_eq!(
        chosen_family(&dir),
        PlatformFamily::Desktop,
        "the stale answer was used for a platform the project no longer declares"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A caller asking for a platform the project does not build for is a mistake
/// in the caller -- the MCP, the CLI, a menu -- and it is told so by name.
#[test]
fn a_family_the_project_does_not_declare_is_refused() {
    use crate::platforms::remember_family;

    let dir = project_with(
        "refuse",
        "[package.metadata.crawrad]\nplatforms = [\"desktop\"]\n",
    );
    let err =
        remember_family(&dir, PlatformFamily::Web).expect_err("it does not build for the browser");
    assert!(
        err.contains("WebAssembly") && err.contains("Desktop"),
        "the refusal should name both what was asked and what the project has: {err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A single-platform project has no question, so it never reads an answer --
/// not even one left behind by hand.
#[test]
fn a_single_platform_project_ignores_an_answer_on_disk() {
    use crate::platforms::chosen_family;

    let dir = project_with("single", "[package.metadata.crawrad]\nplatform = \"web\"\n");
    std::fs::create_dir_all(dir.join(".crawrad")).expect("the .crawrad folder");
    std::fs::write(dir.join(".crawrad/platform.txt"), "desktop").expect("an answer by hand");
    assert_eq!(chosen_family(&dir), PlatformFamily::Web);
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The catalogue and the model must offer the same platforms.**
///
/// `crawrad-actions` cannot see this crate, so `project.run`'s domain is
/// written there by hand. A family added here and not there would be a
/// platform the IDE builds for and no agent can ask for; the other way round
/// is an argument that is accepted and then refused at the last moment.
#[test]
fn the_run_action_offers_every_platform_family() {
    let run = crawrad_actions::catalogue()
        .into_iter()
        .find(|a| a.id == "project.run")
        .expect("project.run is in the catalogue");
    let param = run
        .params
        .iter()
        .find(|p| p.name == "platform")
        .expect("project.run takes a platform");
    let domain = param.domain.expect("the platform argument has a domain");
    let offered: Vec<_> = (domain.values)().into_iter().map(|c| c.id).collect();
    let known: Vec<_> = PlatformFamily::ALL.iter().map(|f| f.key()).collect();
    assert_eq!(
        offered, known,
        "the platforms `project.run` offers are not the ones this crate knows"
    );
    for choice in (domain.values)() {
        let family = PlatformFamily::from_key(choice.id)
            .unwrap_or_else(|| panic!("`{}` is not a platform family", choice.id));
        assert_eq!(
            choice.label,
            family.label(),
            "the catalogue and the model disagree on what to call {}",
            choice.id
        );
    }
}

/// **The question is asked once, and only where there is a question.**
#[test]
fn only_an_unanswered_multi_platform_project_is_asked() {
    use crate::platforms::{must_ask, remember_family};

    let um = project_with(
        "ask-single",
        "[package.metadata.crawrad]\nplatforms = [\"web\"]\n",
    );
    assert!(
        !must_ask(&um),
        "a project of one platform has nothing to ask"
    );
    let _ = std::fs::remove_dir_all(&um);

    let dois = project_with("ask-multi", BOTH);
    assert!(must_ask(&dois), "nobody has answered yet");
    remember_family(&dois, PlatformFamily::Web).expect("the browser is declared");
    assert!(
        !must_ask(&dois),
        "the second Run must not ask again: the answer is written in the project"
    );

    // A project that declares Mobile never opens the old platform dialog:
    // the Run on button in the title bar is the choice now.
    std::fs::write(
        dois.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n[package.metadata.crawrad]\nplatforms = [\"desktop\", \"mobile\"]\n",
    )
    .expect("the project changes its platforms");
    assert!(
        !must_ask(&dois),
        "a project that declares Mobile uses Run on instead of the platform dialog"
    );
    let _ = std::fs::remove_dir_all(&dois);
}

/// **Build opens on what Run runs.** Otherwise the two would disagree about
/// where the program goes, and the dialog would offer to build the wrong
/// thing with everything looking normal.
#[test]
fn the_build_dialog_opens_on_the_platform_the_project_runs_for() {
    use crate::build_settings::{BuildState, TargetPlatform};
    use crate::platforms::remember_family;

    // A project of one platform: the host, exactly as before this issue.
    let one = project_with("build-single", "");
    let mut state = BuildState::default();
    state.ensure_default_targets_for(Some(&one));
    let host = state.selected_targets.clone();
    assert!(
        !host.contains(&TargetPlatform::Wasm32),
        "a desktop project must not open on the browser: {host:?}"
    );
    let _ = std::fs::remove_dir_all(&one);

    // The same project, now building for both, with the browser chosen.
    let both = project_with("build-multi", BOTH);
    remember_family(&both, PlatformFamily::Web).expect("the browser is declared");
    let mut state = BuildState::default();
    state.ensure_default_targets_for(Some(&both));
    assert_eq!(
        state.selected_targets,
        vec![TargetPlatform::Wasm32],
        "Build did not open on the platform this project runs for"
    );

    // A desktop answer brings the host targets back.
    remember_family(&both, PlatformFamily::Desktop).expect("the desktop is declared");
    state.ensure_default_targets_for(Some(&both));
    assert_eq!(
        state.selected_targets, host,
        "going back to the desktop did not bring the host target back"
    );

    // And a tick the person made for that platform is left alone.
    remember_family(&both, PlatformFamily::Web).expect("the browser again");
    state.selected_targets = vec![TargetPlatform::Wasm32];
    state.ensure_default_targets_for(Some(&both));
    assert_eq!(state.selected_targets, vec![TargetPlatform::Wasm32]);
    let _ = std::fs::remove_dir_all(&both);
}
