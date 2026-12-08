//! Whether this machine can build for a target triple, and the single step
//! that installs it when it cannot (#158).
//!
//! The reason this is a module and not four lines in the Run path: the
//! question is asked in three places that must agree — the Environment
//! window, the Build Manager and the web Run — and the wrong answer is
//! expensive. Today a web Run on a machine without `wasm32-unknown-unknown`
//! shows the person `error[E0463]: can't find crate for 'std'`, which is a
//! true sentence about nothing they did.
//!
//! The measurement happens BEFORE the build only when `rustup` can answer.
//! A machine whose Rust came from a distribution package has no `rustup`,
//! and telling that person to run `rustup target add` would be a worse
//! answer than the compiler's own. So "cannot tell" never becomes an offer.

use crawrad_note::note;

/// Whether a `rustup target list` listing names `triple`.
#[note("rust-target-has")]
pub fn has(listing: &str, triple: &str) -> bool {
    // `--installed` prints one triple per line, and the plain `list` prints
    // `<triple> (installed)`. Taking the first word answers both.
    listing
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .any(|w| w == triple)
}

/// Whether the IDE should offer to install `triple` before building.
#[note("rust-target-needs-install")]
pub fn needs_install(triple: &str) -> bool {
    let Some(listing) = installed_listing() else {
        // No rustup, or rustup refused: we do not know, and a guess here
        // would put a command in front of someone who cannot run it.
        return false;
    };
    !has(&listing, triple)
}

/// The target the compiler itself said was missing, if it said so.
#[note("rust-target-asked-for")]
pub fn asked_for(build_output: &str) -> Option<String> {
    // Measured against rustc 1.9x, which prints:
    //   = help: consider downloading the target with `rustup target add
    //     aarch64-linux-android`
    // The phrase around it has changed over the years; the three words that
    // carry the triple have not. Reading them keeps this honest even when
    // the check above said "cannot tell".
    const MARK: &str = "rustup target add ";
    let at = build_output.find(MARK)? + MARK.len();
    let triple: String = build_output[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    (!triple.is_empty()).then_some(triple)
}

/// Installs `triple` with rustup.
///
/// # Errors
///
/// A phrase for the status bar.
#[note("rust-target-install")]
pub fn install(triple: &str) -> Result<(), String> {
    let mut command = crawrad_os::process::no_console("rustup");
    command.args(["target", "add", triple]);
    let outcome = crawrad_os::process::wait(&mut command)?;
    if outcome.success {
        return Ok(());
    }
    Err(outcome
        .report()
        .unwrap_or_else(|| format!("rustup could not install {triple}")))
}

/// What rustup says is installed, or nothing when it cannot be asked.
fn installed_listing() -> Option<String> {
    let mut command = crawrad_os::process::no_console("rustup");
    command.args(["target", "list", "--installed"]);
    let outcome = crawrad_os::process::wait(&mut command).ok()?;
    outcome.success.then(|| outcome.merged())
}

#[cfg(test)]
#[path = "test/rust_target/test.rs"]
mod test;
