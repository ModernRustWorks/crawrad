//! One cargo call, run into a Run card — with the target it needs installed
//! first (#158).
//!
//! Three places in the window used to write the same eleven lines: take the
//! call, make the progress command, stream it, encode each line for the
//! card, and answer the task. They are one line each now, and what they
//! gained by it is the first half: a build for a target this machine does
//! not have used to die in `error[E0463]: can't find crate for 'std'`, a
//! true sentence about nothing the person did.
//!
//! The browser Run has its own path (`web_run`) because it is four steps,
//! only one of which is cargo. This is for the single call: Build, Check,
//! Clean, Run, and the whole workspace.

use crawrad_note::note;
use crawrad_os::process::{CargoCall, Outcome};
use crawrad_os::tasks::Reporter;

use crate::rust_target::TargetGate;

/// Runs `call`, reporting every line into the Run card, and answers the task.
///
/// The target the call names is installed first when the toolchain does not
/// have it, and the card says so while rustup works — that step is tens of
/// megabytes and nobody should watch `Building…` through it.
#[note("build-run-into-card")]
pub fn into_card(call: CargoCall, reporter: Reporter<Outcome>, gate: TargetGate) {
    if let Some(triple) = call.target()
        && (gate.missing)(triple)
    {
        // `Installing` is a word the card reads as an action, so this shows
        // in the headline and not only in the log.
        say(&reporter, &format!("Installing {triple} (target)"));
        let mut watch = |line: &str| say(&reporter, line);
        if let Err(why) = (gate.install)(triple, &mut watch) {
            return reporter.failed(why);
        }
    }
    let mut command = call.progress_command();
    let outcome = crawrad_os::process::stream(
        &mut command,
        |pipe, line| reporter.progress(crate::build_progress::encode_line(pipe, line)),
        || reporter.is_cancelled(),
    );
    match outcome {
        Ok(done) => reporter.done(done),
        Err(error) => reporter.failed(error),
    }
}

/// Sends `line` to the card as though cargo had written it to stderr.
///
/// There is one channel to the card and it carries cargo's lines; a second
/// shape would need the window to learn a second shape. A sentence that
/// reads like cargo's own needs nothing new.
fn say(reporter: &Reporter<Outcome>, line: &str) {
    reporter.progress(crate::build_progress::encode_line(
        crawrad_os::process::Pipe::Stderr,
        line,
    ));
}

#[cfg(test)]
#[path = "test/build_run/test.rs"]
mod test;
