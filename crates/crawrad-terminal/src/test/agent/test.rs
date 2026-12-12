//! The agent's own terminals, as ACP v1 defines them.
use super::*;

/// A command whose answer the SHELL computes -- never an echo of itself.
fn sum() -> (&'static str, Vec<String>) {
    match cfg!(windows) {
        true => ("cmd", vec!["/c".into(), "set /a 20+3".into()]),
        false => ("sh", vec!["-c".into(), "echo $((20+3))".into()]),
    }
}

fn long() -> (&'static str, Vec<String>) {
    match cfg!(windows) {
        true => ("ping", vec!["-n".into(), "30".into(), "127.0.0.1".into()]),
        false => ("sleep", vec!["30".into()]),
    }
}

/// **The output keeps its END**, cut at a character boundary: the
/// protocol truncates "from the beginning ... at a character boundary".
#[test]
fn the_limit_keeps_the_end_on_a_character_boundary() {
    let mut buf = "abcdef".as_bytes().to_vec();
    assert!(keep_tail(&mut buf, Some(3)));
    assert_eq!(buf, b"def");
    // `é` is two bytes: a cut in its middle steps past it, keeping less
    let mut buf = "xé1".as_bytes().to_vec();
    assert!(keep_tail(&mut buf, Some(2)));
    assert_eq!(String::from_utf8(buf).unwrap(), "1");
    let mut buf = b"ab".to_vec();
    assert!(!keep_tail(&mut buf, Some(5)) && !keep_tail(&mut buf, None));
}

/// **create, wait_for_exit, output**: the command runs, ends with its
/// code, and what it wrote is read back.
#[test]
fn a_command_runs_ends_and_is_read() {
    let terms = AgentTerminals::isolated();
    let (cmd, args) = sum();
    let id = terms
        .create(cmd, &args, None, &[], None)
        .expect("the host's shell starts");
    let exit = terms.wait_for_exit(&id).expect("it exits");
    assert_eq!(exit.code, Some(0));
    // the pipes are drained by threads: give them the last bytes
    std::thread::sleep(std::time::Duration::from_millis(200));
    let (out, truncated, ended) = terms.output(&id).expect("still a terminal");
    assert_eq!(out.trim(), "23");
    assert!(!truncated);
    assert_eq!(ended, Some(exit));
    assert_eq!(terms.rows()[0].command, format!("{cmd} {}", args.join(" ")));
}

/// **kill stops it and keeps it readable; release ends the id** -- for
/// the agent. The person still sees the row until they close it.
#[test]
fn kill_keeps_the_terminal_and_release_ends_the_id() {
    let terms = AgentTerminals::isolated();
    let (cmd, args) = long();
    let id = terms.create(cmd, &args, None, &[], None).expect("starts");
    assert!(terms.output(&id).unwrap().2.is_none(), "still running");
    assert!(terms.kill(&id));
    assert!(
        terms.output(&id).expect("readable after kill").2.is_some(),
        "it ended"
    );
    assert!(terms.release(&id));
    assert!(
        terms.output(&id).is_none(),
        "the id answers the agent no more"
    );
    assert_eq!(terms.rows().len(), 1, "the person still sees it");
    terms.forget(&id);
    assert!(terms.rows().is_empty());
}

/// **A command that is not there is refused in words**, not a dead id.
#[test]
fn a_missing_command_is_refused_in_words() {
    let terms = AgentTerminals::isolated();
    let refused = terms.create("no-such-command-crawrad", &[], None, &[], None);
    assert!(refused.unwrap_err().contains("could not be started"));
}
