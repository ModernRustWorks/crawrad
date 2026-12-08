//! **The gates over a terminal that actually runs things** (#168).

use crate::run::{Ran, one_shot_args, run_once};
use crate::session::ShellType;

/// **A command that FAILS is reported as failed.**
///
/// This is the whole point of the change. The panel used to append
/// `[Process completed with exit code 0]` without running anything, so a
/// person could type a command that does not exist and read success.
#[test]
fn a_command_that_fails_does_not_report_success() {
    let shell = host_shell();
    let ran = run_once(shell, ".", "exit 3");
    // THREE, not one. The first draft reported `success` AS a number, so
    // every failure looked like exit code 1 -- and the first version of
    // this test enshrined it. A terminal that rounds every failure to the
    // same code sends a person looking for the wrong bug.
    assert_eq!(
        ran.code,
        Some(3),
        "the shell exited 3 and the panel would have said something else"
    );
    assert!(
        ran.tail().contains("exit code 3"),
        "the line printed after the command must carry the true status: {}",
        ran.tail()
    );
}

/// **What the shell wrote is what the panel shows.**
#[test]
fn the_output_of_the_command_comes_back() {
    let ran = run_once(host_shell(), ".", "echo crawrad-terminal-lives");
    assert_eq!(ran.code, Some(0));
    assert!(
        ran.text.contains("crawrad-terminal-lives"),
        "the command's own output is missing: {:?}",
        ran.text
    );
}

/// **The working directory is honoured.**
///
/// A terminal that ignores it is a terminal that runs the wrong build.
#[test]
fn the_command_runs_where_it_was_told_to() {
    let dir = std::env::temp_dir().join("crawrad-term-cwd");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");
    std::fs::write(dir.join("a-file-only-here.txt"), "marker").expect("the marker file");

    // `type` on cmd, `cat` everywhere else. The first version said `dir`,
    // which exists on Windows and on Linux and NOT on macOS -- that runner
    // answered `bash: dir: command not found`, and the test blamed the
    // working directory for it.
    let read_it = match host_shell() {
        ShellType::Cmd => "type a-file-only-here.txt",
        _ => "cat a-file-only-here.txt",
    };
    let ran = run_once(host_shell(), &dir.display().to_string(), read_it);
    assert_eq!(
        ran.code,
        Some(0),
        "the marker file was not found, so the command did not run in the \
         folder it was given: {:?}",
        ran.text
    );
    assert!(
        ran.text.contains("marker"),
        "the file's contents did not come back: {:?}",
        ran.text
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A shell that cannot be started is not a command that failed.**
///
/// The panel says so, because "exit code 1" for a missing shell sends a
/// person looking for a bug in their own command.
#[test]
fn a_shell_that_is_not_there_says_so() {
    let ran = Ran {
        text: String::new(),
        code: None,
    };
    assert!(ran.tail().contains("could not be started"));
}

/// **Each shell gets ITS flags.** Handing pwsh's flag to `cmd` would run
/// nothing and exit zero, which is the silent failure this file exists for.
#[test]
fn every_shell_has_its_own_one_shot_flags() {
    // Per platform: this variant is `cmd` on Windows and the system shell
    // everywhere else, and `sh /c` would look for a file called `/c`.
    let esperado: &[&str] = match cfg!(windows) {
        true => &["/c", "dir"],
        false => &["-c", "dir"],
    };
    assert_eq!(one_shot_args(ShellType::Cmd, "dir"), esperado);
    assert_eq!(
        one_shot_args(ShellType::Pwsh, "dir"),
        ["-NoProfile", "-Command", "dir"]
    );
    assert_eq!(
        one_shot_args(ShellType::GitBash, "ls"),
        ["-c".to_string(), "ls".to_string()]
    );
    assert_eq!(
        one_shot_args(ShellType::Wsl, "ls"),
        ["-e", "bash", "-c", "ls"]
    );
}

/// The shell every machine running these tests has.
fn host_shell() -> ShellType {
    match cfg!(windows) {
        true => ShellType::Cmd,
        false => ShellType::GitBash,
    }
}
