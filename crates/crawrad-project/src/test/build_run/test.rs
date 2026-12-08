use crawrad_os::process::{CargoCall, Outcome};
use crawrad_os::tasks::{TaskEvent, TaskManager};

use super::into_card;
use crate::build_progress::{BuildProgress, decode_line};
use crate::rust_target::TargetGate;

/// Written by the stub below, which is a `fn` and so cannot capture.
static ASKED_TO_INSTALL: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Runs `call` with `gate` in a real task and gives the card it filled,
/// together with the task's own answer.
fn run(call: CargoCall, gate: TargetGate) -> (BuildProgress, Option<bool>) {
    let mut tasks: TaskManager<Outcome> = TaskManager::new();
    let line = format!("cargo {}", call.target().unwrap_or("host"));
    tasks.spawn("build", move |reporter| into_card(call, reporter, gate));
    let mut card = BuildProgress::new("Building", "demo", &line);
    let mut answer = None;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while answer.is_none() {
        for (_, event) in tasks.drain() {
            match event {
                TaskEvent::Progress(text) => {
                    if let Some((pipe, line)) = decode_line(&text) {
                        card.feed(pipe, line);
                    }
                }
                TaskEvent::Done(outcome) => answer = Some(outcome.success),
                TaskEvent::Failed(_) => answer = Some(false),
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the task never answered"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    (card, answer)
}

#[test]
fn a_host_build_asks_nothing_about_targets() {
    // `cargo --version` is the cheapest real cargo call there is, and it
    // names no target: there is no question to ask, and asking anyway would
    // put rustup in the way of every ordinary build.
    let gate = TargetGate {
        missing: |_| panic!("a build that names no target must not be asked"),
        install: |_, _| panic!("and nothing may be installed"),
    };
    let (card, answer) = run(CargoCall::new(["--version"], "."), gate);
    assert_eq!(answer, Some(true));
    // Cargo's own output reached the card.
    assert!(card.log_text().contains("cargo "), "{}", card.log_text());
}

#[test]
fn a_cross_build_installs_the_target_first_and_the_card_says_so() {
    ASKED_TO_INSTALL.lock().unwrap().clear();
    let gate = TargetGate {
        missing: |triple| triple == "aarch64-linux-android",
        install: |triple, watch| {
            ASKED_TO_INSTALL.lock().unwrap().push(triple.to_string());
            // What rustup says while it fetches tens of megabytes.
            watch("info: downloading component 'rust-std' for 'aarch64-linux-android'");
            Ok(())
        },
    };
    // The build itself fails at once -- there is no such package -- and that
    // is fine: what is under test is the step BEFORE it.
    let call = CargoCall::new(
        ["build", "--target", "aarch64-linux-android", "-p", "nope"],
        ".",
    );
    let (card, answer) = run(call, gate);
    assert_eq!(answer, Some(false));
    assert_eq!(
        *ASKED_TO_INSTALL.lock().unwrap(),
        ["aarch64-linux-android"],
        "the target was not installed exactly once"
    );
    // In the HEADLINE, not only in the log: `Installing` is a word the card
    // reads as an action, which is the whole reason the sentence is shaped
    // like cargo's.
    let log = card.log_text();
    assert!(
        log.contains("Installing aarch64-linux-android (target)"),
        "{log}"
    );
    // And rustup's own line is there, so a long download does not look like
    // a hung Run.
    assert!(log.contains("downloading component 'rust-std'"), "{log}");
}

#[test]
fn an_install_that_fails_stops_the_build_instead_of_letting_it_die_in_e0463() {
    let gate = TargetGate {
        missing: |_| true,
        install: |triple, _| Err(format!("rustup could not install {triple}")),
    };
    let call = CargoCall::new(["build", "--target", "thumbv7em-none-eabihf"], ".");
    let (_, answer) = run(call, gate);
    assert_eq!(
        answer,
        Some(false),
        "a build without its target must not be attempted: that is the \
         `can't find crate for 'std'` this whole path exists to prevent"
    );
}
