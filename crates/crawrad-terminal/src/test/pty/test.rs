//! **The gates over a terminal that stays alive** (#168).
//!
//! Every one of these drives a REAL shell in a REAL pty. They are not
//! `#[ignore]`d: a terminal nobody starts in the suite is a terminal that
//! breaks on somebody's machine and nowhere else.

use std::time::{Duration, Instant};

use crate::pty::{Grab, GridSize, LiveTerminal};
use crate::session::ShellType;

/// Waits for the screen to contain `needle`, and gives up saying what it
/// saw instead -- a timeout with no transcript is an afternoon lost.
fn wait_for(term: &LiveTerminal, needle: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let text = term.text();
        if text.contains(needle) {
            return text;
        }
        if Instant::now() > deadline {
            panic!("the terminal never showed `{needle}`. What it shows:\n{text}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Waits for a row that **BEGINS** with `prefix`, and gives its number.
///
/// Not [`wait_for`], and the difference is a defect this file had three times
/// over: a shell ECHOES the command before it runs it, so a needle that is
/// also in the command TYPED is satisfied by our own typing, and the test
/// passes without the shell ever having answered.
///
/// The echoed line begins with the PROMPT. A row that begins with the marker
/// is therefore the answer and nothing else. The LAST such row, because the
/// screen may hold answers to earlier commands.
fn wait_for_row(term: &LiveTerminal, prefix: &str) -> usize {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let found = term
            .lines()
            .iter()
            .enumerate()
            .filter(|(_, line)| line.starts_with(prefix))
            .map(|(index, _)| index)
            .next_back();
        if let Some(index) = found {
            return index;
        }
        if Instant::now() > deadline {
            panic!(
                "no row of the terminal begins with `{prefix}`. What it shows:\n{}",
                term.text()
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The shell every machine running these tests has.
fn host_shell() -> ShellType {
    match cfg!(windows) {
        true => ShellType::Cmd,
        false => ShellType::GitBash,
    }
}

/// **A command typed into the terminal runs, and its output appears.**
#[test]
fn the_shell_answers_what_is_typed_into_it() {
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo crawrad-pty-lives");

    // NOT `wait_for`: the shell echoes what we typed, and the marker is in
    // what we typed. A row that BEGINS with it is the shell's own answer.
    let row = wait_for_row(&term, "crawrad-pty-lives");

    let lines = term.lines();
    assert_eq!(
        lines[row].trim_end(),
        "crawrad-pty-lives",
        "the answer row carries more than the answer:\n{}",
        term.text()
    );
}

/// **The prompt SURVIVES between commands**, and that is the whole reason
/// this exists beside `run_once`.
///
/// `cd` into a folder, then ask where we are: a one-shot runner answers
/// the old folder, because its shell died with the first command.
#[test]
fn a_cd_sticks_for_the_next_command() {
    let dir = std::env::temp_dir().join("crawrad-pty-cd");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch folder");

    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    // `/d` on cmd, because the scratch folder is on another DRIVE and a bare
    // `cd` does not cross one -- it changes that drive's own folder and stays
    // where it is, silently. The test that used to be here never caught it:
    // it waited for the folder name, which is in the `cd` line we typed.
    let go_there = match host_shell() {
        ShellType::Cmd => format!("cd /d {}", dir.display()),
        _ => format!("cd {}", dir.display()),
    };
    term.send_line(&go_there);
    // The folder is asked for through the shell's OWN variable, in brackets.
    // Typing `cd` or `pwd` and waiting for the folder name proves nothing:
    // the `cd` we typed to GET here has the name in it, and the shell echoes
    // it. Nothing we typed begins with a bracket.
    let where_am_i = match host_shell() {
        ShellType::Cmd => "echo [%CD%]",
        _ => "echo \"[$PWD]\"",
    };
    term.send_line(where_am_i);
    let row = wait_for_row(&term, "[");

    let lines = term.lines();
    assert!(
        lines[row].contains("crawrad-pty-cd"),
        "the second command did not run where the first one left us. \
         It answered {:?}:\n{}",
        lines[row],
        term.text()
    );
    drop(term);
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A line that overruns the grid is still readable**: the emulator wraps
/// it, which is the job a `Vec<String>` buffer never did.
#[test]
fn a_long_line_wraps_instead_of_vanishing() {
    let size = GridSize {
        columns: 20,
        lines: 10,
    };
    let term = LiveTerminal::start(host_shell(), ".", size).expect("the shell has to start");
    term.send_line("echo abcdefghijklmnopqrstuvwxyz0123456789");

    // The command we typed wraps as well, so joining the WHOLE screen finds
    // the tail in our own typing. Only the answer's own rows count.
    let row = wait_for_row(&term, "abcdefghij");
    let lines = term.lines();
    let joined: String = lines[row..]
        .iter()
        .map(|line| line.trim_end())
        .collect::<Vec<_>>()
        .join("");
    let screen = term.text();
    assert!(
        joined.contains("uvwxyz0123456789"),
        "the tail of a wrapped line is missing, so the grid is dropping \
         what does not fit:\n{screen}"
    );
}

/// **A shell that is not on this machine fails with a phrase**, not a
/// panic and not a silent empty panel.
#[test]
fn a_shell_that_is_not_installed_is_refused_in_words() {
    // WSL is the one that is legitimately absent from a plain machine, and
    // the panel has to say so rather than show an empty grid for ever.
    let refused = LiveTerminal::start(ShellType::Wsl, ".", GridSize::default());
    if let Err(why) = refused {
        assert!(
            !why.is_empty() && why.contains("could not be started"),
            "a missing shell must be refused in words: {why}"
        );
    }
}

/// **A tab opened by the model has a shell running in it**, and typing
/// into the model reaches that shell.
///
/// This is the seam between the panel and the pty: the panel only ever
/// calls the model, so if the model does not carry the shell, the panel
/// shows a dead screen and nobody can tell why.
#[test]
fn a_tab_opened_by_the_model_has_a_shell_in_it() {
    use crate::TerminalModel;

    let mut model = TerminalModel::new();
    assert!(
        model.active_text().is_none(),
        "the Welcome tab is a page, not a shell, and must not claim to be one"
    );

    model.open_live_shell(host_shell(), ".");
    model.send_line("echo model-reaches-the-shell");

    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let shown = model.active_text().unwrap_or_default();
        if shown.contains("model-reaches-the-shell") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the model never showed the output of what it typed:\n{shown}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// **Closing a tab closes its shell.** A panel that forgets a tab must not
/// leave a process behind.
#[test]
fn closing_a_tab_takes_its_shell_with_it() {
    use crate::TerminalModel;

    let mut model = TerminalModel::new();
    let index = model.open_live_shell(host_shell(), ".");
    assert!(model.active_text().is_some(), "the tab has a shell");
    model.close_session(index);
    assert!(
        model.active_text().is_none(),
        "the shell outlived the tab that owned it"
    );
}

/// Waits for the screen to contain `needle`, and answers whether it ever did
/// -- for the case where NOT appearing is the thing being measured.
fn appears_within(term: &LiveTerminal, needle: &str, secs: u64) -> bool {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        if term.text().contains(needle) {
            return true;
        }
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// **A marker the shell has to COMPUTE**, and the reason it is not a plain
/// word.
///
/// A Unix pty echoes the typed line back to the screen the moment it is
/// typed, even while a command is running. So a test that types
/// `echo crawrad-ok` and then looks for `crawrad-ok` finds it either way:
/// the echo of the INPUT, not the output of the command. Measured on
/// 09/12/2026, when macOS failed the control test and Windows had passed
/// the real one for the wrong reason -- `cmd` happens not to echo while a
/// child runs.
///
/// The way out is a marker that cannot appear in the typed text: the shell
/// is given a sum, and only its ANSWER is searched for.
fn computed_marker() -> (String, String, &'static str) {
    match host_shell() {
        ShellType::Cmd => (
            "set /a m=20+3".to_string(),
            "echo craw%m%rad".to_string(),
            "craw23rad",
        ),
        _ => (
            "m=$((20+3))".to_string(),
            "echo \"craw${m}rad\"".to_string(),
            "craw23rad",
        ),
    }
}

/// A command that keeps the shell busy for longer than any wait here.
fn a_long_command() -> &'static str {
    match host_shell() {
        ShellType::Cmd => "ping -n 40 127.0.0.1",
        _ => "echo 127.0.0.1; sleep 40",
    }
}

/// Waits for [`a_long_command`] to say something of its own.
///
/// Not a fixed wait: measured on 25/12/2026, on a computer with every core busy
/// `ping` was not running yet two seconds after it was typed. The interrupt went to
/// a shell with nothing to stop, and the forty seconds began after it.
fn wait_for_the_long_command(term: &LiveTerminal) {
    let deadline = Instant::now() + Duration::from_secs(30);
    // The line typed has the address once; what the command prints has it again
    while term.text().matches("127.0.0.1").count() < 2 {
        assert!(
            Instant::now() < deadline,
            "the long command did not even start. What it shows:\n{}",
            term.text()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// **The panel stops what it started**, which is the first thing #200 asks
/// for: a panel that starts what it cannot stop is a defect.
///
/// Measured the only way that proves it: give the shell a command that takes
/// forty seconds, interrupt it, and ask the shell for a sum. A shell still
/// chewing the long command cannot answer, so the ANSWER coming back IS the
/// interrupt. Without the interrupt the same test waits the command out --
/// which is why the second half of this pair exists.
#[test]
fn an_interrupt_frees_the_shell_for_the_next_command() {
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    let (setup, ask, answer) = computed_marker();
    term.send_line(a_long_command());
    wait_for_the_long_command(&term);

    term.interrupt();
    term.send_line(&setup);
    term.send_line(&ask);
    assert!(
        appears_within(&term, answer, 15),
        "the shell never came back after the interrupt. What it shows:\n{}",
        term.text()
    );
}

/// **The same shell, NOT interrupted, never answers** -- so the test above
/// is measuring the interrupt and not the shell's patience.
#[test]
fn without_the_interrupt_the_shell_stays_busy() {
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    let (setup, ask, answer) = computed_marker();
    term.send_line(a_long_command());
    term.send_line(&setup);
    term.send_line(&ask);
    assert!(
        !appears_within(&term, answer, 10),
        "the busy shell answered a sum it could not have run. What it shows:\n{}",
        term.text()
    );
}

/// **A command that makes the shell report the width the PTY told it.**
///
/// This is the half that matters, and the half a parser resized on its own
/// would not prove: `cargo` lays out its columns from the width the pty
/// reports, so a panel dragged wider has to reach the program, not just the
/// grid we draw.
///
/// `stty size` writes `lines columns` on Unix. On Windows `mode con` writes
/// a little report whose labels are TRANSLATED -- a pt-BR Windows says
/// `Colunas:` -- so parsing it would pass on my machine and fail on a
/// German one. PowerShell's `RawUI` reads the pseudo-console directly and
/// says the number alone, in every locale.
fn ask_the_width() -> &'static str {
    match host_shell() {
        ShellType::Cmd => "powershell -NoProfile -Command \"$Host.UI.RawUI.WindowSize.Width\"",
        _ => "stty size",
    }
}

#[test]
fn a_resized_panel_tells_the_shell_and_the_shell_repeats_the_new_width() {
    // 120 is the default; 64 is a panel someone dragged narrow.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo crawrad-ready");
    wait_for(&term, "crawrad-ready");

    term.resize(GridSize {
        columns: 64,
        lines: 20,
    });
    assert_eq!(term.size().columns, 64, "the grid did not take the size");

    term.send_line(ask_the_width());
    let screen = wait_for(&term, "64");
    // The number has to appear on a line of its OWN answer, not merely
    // somewhere on a screen that still carries the command we typed.
    let answered = screen
        .lines()
        .filter(|l| !l.contains("stty") && !l.contains("RawUI"))
        .any(|l| l.split_whitespace().any(|word| word == "64"));
    assert!(
        answered,
        "the shell was never told the panel is 64 columns wide:\n{screen}"
    );
}

#[test]
fn a_size_of_zero_is_ignored_because_a_panel_measures_zero_before_its_first_layout() {
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    let was = term.size();
    term.resize(GridSize {
        columns: 0,
        lines: 0,
    });
    assert_eq!(term.size(), was, "zero must not reach the shell");
    term.resize(GridSize {
        columns: 80,
        lines: 0,
    });
    assert_eq!(
        term.size(),
        was,
        "zero lines must not reach the shell either"
    );
}

#[test]
fn what_scrolled_off_is_still_there_and_scrolling_up_reaches_it() {
    // #200 says "the grid is what fits; what scrolled off is gone". That was
    // wrong about the CAUSE, and the measurement is in this test:
    // `alacritty_terminal` keeps 10 000 lines of history by default, so
    // nothing was ever lost -- `lines` threw it away on the way to the
    // screen by reading only the visible rows.
    let term = LiveTerminal::start(
        host_shell(),
        ".",
        GridSize {
            columns: 80,
            lines: 6,
        },
    )
    .expect("the host's own shell has to start");
    term.send_line("echo crawrad-oldest-line");
    wait_for(&term, "crawrad-oldest-line");
    for i in 0..20 {
        term.send_line(&format!("echo crawrad-filler-{i}"));
    }
    wait_for(&term, "crawrad-filler-19");

    // It is off the screen: this is the defect as a person meets it.
    let screen = term.lines().join("\n");
    assert!(
        !screen.contains("crawrad-oldest-line"),
        "the grid is six lines tall, so the first line cannot still be on it:\n{screen}"
    );

    // And it is in the history, which is the part nobody was reading.
    let history = term.scrollback();
    assert!(history > 6, "nothing was kept above the screen: {history}");

    let scrolled = term.lines_from(history).join("\n");
    assert!(
        scrolled.contains("crawrad-oldest-line"),
        "scrolled to the top, the first line did not come back. \
         History is {history} lines. What came back:\n{scrolled}"
    );
}

#[test]
fn scrolling_past_the_top_stops_at_the_top_instead_of_failing() {
    // A scroll gesture should not have to know the history's size to ask,
    // and reaching the end of a list is not an error anywhere else either.
    let term = LiveTerminal::start(
        host_shell(),
        ".",
        GridSize {
            columns: 80,
            lines: 6,
        },
    )
    .expect("the host's own shell has to start");
    term.send_line("echo crawrad-anchor");
    wait_for(&term, "crawrad-anchor");

    let top = term.lines_from(term.scrollback());
    let way_past = term.lines_from(usize::MAX);
    assert_eq!(way_past, top, "past the top must be the top");
}

#[test]
fn asking_for_no_scroll_is_exactly_the_visible_screen() {
    // `lines_from(0)` and `lines` must not be two answers about the same
    // rows: they share one row reader precisely so they cannot drift.
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo crawrad-same");
    wait_for(&term, "crawrad-same");
    assert_eq!(term.lines_from(0), term.lines());
}

/// **Reading the grid in colour does not change what it says** (#200).
///
/// `painted_lines` and `lines` read the same cells; one keeps the colour and
/// the other does not. A reader that dropped a character, doubled one, or
/// trimmed a different amount would be showing the person a different build
/// from the one that ran.
#[test]
fn the_coloured_reading_of_the_screen_says_exactly_what_the_plain_one_says() {
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo painted-and-plain");
    wait_for(&term, "painted-and-plain");

    let plain = term.lines();
    let painted: Vec<String> = term
        .painted_lines()
        .iter()
        .map(|runs| runs.iter().map(|run| run.text.as_str()).collect())
        .collect();

    assert_eq!(
        painted, plain,
        "the coloured reading and the plain one disagree about the screen"
    );
}

// --- selection and copy (#200) ---------------------------------------------

/// A row of `lines()` as the grid numbers it, which is what a gesture takes.
///
/// 0 is the top of the SCREEN and scrollback is negative, so an index into
/// what is on screen is the same number.
fn grid_row(index: usize) -> i32 {
    i32::try_from(index).expect("the screen is not that tall")
}

#[test]
fn the_row_found_is_the_latest_answer_and_not_an_older_one() {
    // Two commands, one marker. The screen then carries the OLD answer as
    // well, and a test that read the first one would be reading history.
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-twice");
    let first = wait_for_row(&term, "SELECTME-twice");

    term.send_line("echo SELECTME-twice");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let carried = term
            .lines()
            .iter()
            .filter(|line| line.starts_with("SELECTME-twice"))
            .count();
        if carried >= 2 {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the second answer never came:\n{}",
            term.text()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let second = wait_for_row(&term, "SELECTME-twice");

    assert!(
        second > first,
        "the older answer was found: row {first} again instead of a later one"
    );
}

#[test]
fn nothing_selected_is_nothing_and_not_an_empty_string() {
    // A panel that copied "" over the person's clipboard would have thrown
    // away what was on it.
    let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");

    assert_eq!(term.selected(), None);
    assert!(term.selected_cells().is_none());
}

#[test]
fn a_whole_line_swept_over_is_the_text_that_goes_on_the_clipboard() {
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-alpha beta");
    let row = grid_row(wait_for_row(&term, "SELECTME-"));

    term.start_select(row, 0, Grab::Lines);

    let copied = term.selected().expect("something is selected");
    assert_eq!(
        copied.trim_end(),
        "SELECTME-alpha beta",
        "copied {copied:?}"
    );
}

#[test]
fn a_double_click_takes_the_whole_word_and_not_the_character_under_it() {
    // The expansion is the terminal's: where a word ends is its decision, and
    // it already makes it for every other terminal built on it.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-alpha beta");
    let row = grid_row(wait_for_row(&term, "SELECTME-"));

    term.start_select(row, 3, Grab::Word);

    let copied = term.selected().expect("something is selected");
    assert_eq!(
        copied, "SELECTME-alpha",
        "a word grab took {copied:?} instead of the word"
    );
}

#[test]
fn a_selection_dragged_right_to_left_comes_back_with_its_ends_in_order() {
    // A drawer must never have to ask which way round the person dragged.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-alpha beta");
    let row = grid_row(wait_for_row(&term, "SELECTME-"));

    term.start_select(row, 10, Grab::Cells);
    term.extend_select(row, 2);

    let range = term.selected_cells().expect("a range");
    assert!(
        range.start <= range.end,
        "the ends came back the wrong way round: {range:?}"
    );
    let copied = term.selected().expect("something is selected");
    assert!(
        "SELECTME-alpha beta".contains(copied.trim()),
        "copied {copied:?}, which is not part of the line"
    );
}

#[test]
fn a_second_gesture_starts_over_instead_of_growing_the_first() {
    // The person clicked somewhere else. Growing the old selection to meet
    // the new click is the defect this test exists for.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-alpha beta");
    let row = grid_row(wait_for_row(&term, "SELECTME-"));

    term.start_select(row, 0, Grab::Cells);
    term.extend_select(row, 18);
    let wide = term.selected().expect("the first selection");

    term.start_select(row, 0, Grab::Cells);
    term.extend_select(row, 3);
    let narrow = term.selected().expect("the second selection");

    assert!(
        narrow.len() < wide.len(),
        "the second gesture grew the first: {wide:?} then {narrow:?}"
    );
}

#[test]
fn clearing_the_selection_leaves_nothing_to_copy() {
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-alpha beta");
    let row = grid_row(wait_for_row(&term, "SELECTME-"));
    term.start_select(row, 0, Grab::Lines);
    assert!(term.selected().is_some(), "nothing was selected to clear");

    term.clear_select();

    assert_eq!(term.selected(), None);
    assert!(term.selected_cells().is_none());
}

#[test]
fn dragging_with_nothing_started_is_not_a_failure_and_selects_nothing() {
    // A panel reports mouse movement whether or not a button is down.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");

    term.extend_select(0, 5);

    assert_eq!(term.selected(), None);
}

#[test]
fn a_block_grab_takes_a_rectangle_and_not_the_lines_between() {
    // How a column of numbers is taken out of a table. A `Cells` grab over
    // the same two corners takes everything in between as well.
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    term.send_line("echo SELECTME-first");
    let first = grid_row(wait_for_row(&term, "SELECTME-first"));
    term.send_line("echo SELECTME-second");
    let second = grid_row(wait_for_row(&term, "SELECTME-second"));

    term.start_select(first, 0, Grab::Block);
    term.extend_select(second, 8);
    let block = term.selected().expect("a block selection");

    term.start_select(first, 0, Grab::Cells);
    term.extend_select(second, 8);
    let cells = term.selected().expect("a cell selection");

    assert!(
        block.len() < cells.len(),
        "the block took as much as the sweep did: {block:?} against {cells:?}"
    );
    assert!(
        block.contains("SELECTME"),
        "the block took {block:?}, which is not the left edge of both rows"
    );
}

/// **One frame of the screen says where the cursor is, and scrolling up
/// takes it with the view.**
///
/// The terminal is typed INTO, so the view has to draw a cursor where the
/// shell's is; scrolled up, the cursor moves down with the lines and leaves
/// the screen, and asking for more history than there is stops at the top.
/// `line60` is COMPUTED by the shell's loop -- the command typed says
/// `line%i`/`line$i`, never `line60` -- so the wait cannot be met by the echo.
#[test]
fn a_screenful_carries_the_cursor_and_scrolls_with_the_view() {
    let term = LiveTerminal::start(
        host_shell(),
        ".",
        GridSize {
            columns: 60,
            lines: 6,
        },
    )
    .expect("the host's own shell has to start");
    let lines = match host_shell() {
        ShellType::Cmd => "for /L %i in (1,1,60) do @echo line%i",
        _ => "for i in $(seq 1 60); do echo line$i; done",
    };
    term.send_line(lines);
    wait_for(&term, "line60");
    // the prompt comes back under the last line; give it the time to
    std::thread::sleep(Duration::from_millis(400));

    let now = term.screen(0);
    assert_eq!(now.rows.len(), 6, "a screenful is the grid's height");
    let (row, _) = now.cursor.expect("a prompt shows its cursor");
    assert!(
        now.history > 0,
        "sixty lines in a six-line grid left no history"
    );

    let up = term.screen(1);
    assert_eq!(
        up.cursor.map(|(r, _)| r),
        (row + 1 < 6).then_some(row + 1),
        "one line up, the cursor moves one row down or leaves the screen"
    );
    let top = term.screen(usize::MAX);
    assert_eq!(
        top.cursor, None,
        "at the top of the history the prompt is out of sight"
    );
    assert_eq!(
        top,
        term.screen(now.history),
        "further up than the history stops at its top"
    );
}

/// **Three clicks on a line, then a copy, gives the line** -- and the
/// screen shows the selection until the copy clears it. `craw23rad` is
/// COMPUTED by the shell, so the row found is the answer, never the echo
/// of the command that asked for it.
#[test]
fn a_selected_line_is_shown_and_copied() {
    use crawrad_term_screen::TermGesture;
    let mut term = LiveTerminal::start(host_shell(), ".", GridSize::default())
        .expect("the host's own shell has to start");
    let (setup, ask, answer) = computed_marker();
    term.send_line(&setup);
    term.send_line(&ask);
    wait_for(&term, answer);
    let row = term
        .lines()
        .iter()
        .position(|l| l.trim() == answer)
        .expect("the answer on a line of its own");

    term.apply(TermGesture::Select {
        line: row as i32,
        column: 2,
        clicks: 3,
        block: false,
    });
    let shown = term.screen(0).selected;
    assert!(
        shown.iter().any(|(r, first, _)| *r == row && *first == 0),
        "{shown:?}"
    );

    let copied = term
        .apply(TermGesture::Copy)
        .expect("a copy of the selection");
    assert_eq!(copied.trim(), answer);
    assert!(
        term.screen(0).selected.is_empty(),
        "the copy clears the selection"
    );
}

/// **Kill All kills**: it used to empty the list and leave every shell
/// running, unseen. And a split opens a second shell of the same kind
/// BESIDE the first, which stays the one shown.
#[test]
fn kill_all_ends_every_shell_and_a_split_opens_one_beside() {
    let mut term = crate::TerminalModel::new();
    term.open_live_shell(host_shell(), ".");
    assert_eq!(term.running(), 1);

    term.split_shell(0);
    assert_eq!(term.running(), 2, "the split started a shell of its own");
    let rows = term.shell_rows();
    assert!(
        rows[0].active && !rows[0].split,
        "the first stays the one shown"
    );
    assert!(rows[1].split, "the new one is beside it");
    assert!(term.split_live_mut().is_some());

    term.close_all();
    assert_eq!(term.running(), 0, "Kill All left shells running");
    assert!(term.split_live_mut().is_none());
}

/// **Two shells opened in the same instant are two shells.** Their ids
/// came from the clock's nanoseconds % 9000; a collision replaced the first
/// shell with the second.
#[test]
fn two_shells_opened_at_once_are_two_running_shells() {
    let mut term = crate::TerminalModel::new();
    term.open_live_shell(host_shell(), ".");
    term.open_live_shell(host_shell(), ".");
    assert_eq!(term.running(), 2);
}

/// **An agent types into the panel and reads it back** (#258): what
/// `terminal.send` types runs in the shell the person sees, and
/// `view.get_terminal` shows the screen -- with the answer the shell
/// COMPUTED, never the echo of the line typed.
#[test]
fn send_types_into_the_shown_shell_and_snapshot_reads_it() {
    let mut term = crate::TerminalModel::new();
    term.agent = crate::agent::AgentTerminals::isolated();
    let none = term.send_json(&serde_json::json!({ "text": "x" }));
    assert_eq!(none["sent"], false, "no shell open: said, not pretended");
    assert!(term.snapshot()["screen"].is_null());

    term.open_live_shell(host_shell(), ".");
    let (setup, ask, answer) = computed_marker();
    assert_eq!(
        term.send_json(&serde_json::json!({ "text": setup }))["sent"],
        true
    );
    term.send_json(&serde_json::json!({ "text": ask }));
    wait_for(term.active_live().expect("live"), answer);
    let snap = term.snapshot();
    let screen = snap["screen"].as_str().expect("the screen's text");
    assert!(screen.lines().any(|l| l.trim() == answer), "{screen}");
    assert_eq!(snap["sessions"][0]["active"], true);

    let wrong = term.send_json(&serde_json::json!({ "text": "x", "row": 7 }));
    assert!(
        wrong["error"]
            .as_str()
            .unwrap()
            .contains("no session row 7")
    );
}

/// **Shells opened at the same moment all end when their sessions close**
/// (#375). One at a time they did; opened in parallel, as the test suite opens
/// them, some stayed running after their session was gone -- each holding the
/// folder it started in busy, so a finished worktree could not be deleted.
#[cfg(windows)]
#[test]
fn shells_opened_together_all_end_when_closed() {
    let pids: Vec<u32> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                let term = LiveTerminal::start(host_shell(), ".", GridSize::default())
                    .expect("the shell has to start");
                let pid = term.shell_pid.expect("the session knows its shell");
                drop(term);
                pid
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| t.join().expect("the thread ends"))
        .collect();
    let running = |pid: u32| {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .output()
            .expect("tasklist runs");
        String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\""))
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut left: Vec<u32> = pids.clone();
    while !left.is_empty() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(200));
        left.retain(|&pid| running(pid));
    }
    for pid in &left {
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .output();
    }
    assert!(
        left.is_empty(),
        "shells {left:?} of {pids:?} outlived their sessions"
    );
}

/// A console program that speaks, listens, and stays when it is told to.
fn talking_program(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("crawrad-{name}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).expect("the folder of the program");
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n"
    );
    std::fs::write(root.join("Cargo.toml"), manifest).expect("its manifest");
    let main = r#"fn main() {
    println!("say something");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    match line.trim().parse::<u32>() {
        Ok(n) => println!("twice is {}", n * 2),
        Err(_) => std::thread::sleep(std::time::Duration::from_secs(600)),
    }
}"#;
    std::fs::write(root.join("src/main.rs"), main).expect("its code");
    root
}

/// Waits until the program Run started is over, and gives the terminal's words.
fn after_the_end(term: &crate::TerminalModel) -> String {
    let deadline = Instant::now() + Duration::from_secs(60);
    while term.running_program().is_some() {
        assert!(
            Instant::now() < deadline,
            "it never ended: {:?}",
            term.active_text()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    term.active_text().expect("its terminal stays")
}

/// Waits for `needle` for as long as a first build may take.
fn wait_for_build(term: &crate::TerminalModel, needle: &str) {
    let deadline = Instant::now() + Duration::from_secs(120);
    while !term.active_text().is_some_and(|t| t.contains(needle)) {
        let shown = term.active_text();
        assert!(Instant::now() < deadline, "no `{needle}` in {shown:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// **Run shows what a console program says, and it hears what is typed.** It used to run
/// with its output nowhere and nothing to read from.
#[test]
fn a_console_program_is_seen_and_heard_and_ends() {
    let root = talking_program("run_heard");
    let mut term = crate::TerminalModel::new();
    let said = term.run_program("run_heard", &root.to_string_lossy());
    assert_eq!(said, "built — run_heard runs in the Terminal");
    assert_eq!(term.shell_rows()[0].title, "run_heard");
    wait_for_build(&term, "say something");
    assert!(term.running_program().is_some(), "it waits to be answered");

    term.send_line("21");
    wait_for_build(&term, "twice is 42");
    let shown = after_the_end(&term);
    assert!(shown.contains("twice is 42"), "{shown}");
    assert!(!term.stop_program(), "nothing is left to stop");

    term.free_program();
    assert_eq!(term.running(), 1, "a program that ended keeps its screen");
    drop(term);
    std::fs::remove_dir_all(root).ok();
}

/// **Stop ends a program that would not**, and the next run takes the place of the last:
/// its file is free to be built again, and terminals do not pile up.
#[test]
fn a_console_program_is_stopped_and_run_again() {
    let root = talking_program("run_stopped");
    let folder = root.to_string_lossy().into_owned();
    let mut term = crate::TerminalModel::new();
    assert!(!term.stop_program(), "nothing ran yet");
    term.open_live_shell(host_shell(), ".");
    term.run_program("run_stopped", &folder);
    wait_for_build(&term, "say something");
    term.send_line("stay");
    assert!(term.stop_program());
    after_the_end(&term);

    term.run_program("run_stopped", &folder);
    wait_for_build(&term, "say something");
    assert_eq!(
        term.running(),
        2,
        "the person's own terminal, and one of Run"
    );
    term.free_program();
    assert_eq!(term.running(), 1, "it was still running: it goes");
    drop(term);
    std::fs::remove_dir_all(root).ok();
}

/// **What cannot run says why where the person looks**, and leaves nothing running.
#[test]
fn a_program_that_is_not_there_says_so_in_its_terminal() {
    let root = talking_program("run_missing");
    let mut term = crate::TerminalModel::new();
    term.run_program("another_name", &root.to_string_lossy());
    wait_for_build(&term, "error");
    let shown = after_the_end(&term);
    assert!(shown.contains("another_name"), "{shown}");

    // Off Windows the shell starts all the same, and it is cargo that says no.
    if cfg!(windows) {
        let nowhere = root.join("gone");
        let said = term.run_program("run_missing", &nowhere.to_string_lossy());
        let refused = said.starts_with("built, but could not run run_missing");
        assert!(refused, "{said}");
        assert!(!term.stop_program());
    }
    drop(term);
    std::fs::remove_dir_all(root).ok();
}

/// **The only terminal closes too.** The IDE starts from the default model, which had no
/// Welcome page: its first terminal was the last tab, and the bin on it did nothing.
#[test]
fn the_first_terminal_of_the_ide_can_be_closed() {
    let mut term = crate::TerminalModel::default();
    term.open_live_shell(host_shell(), ".");
    assert_eq!(term.running(), 1);
    term.close_active();
    assert_eq!(term.running(), 0);
    assert!(term.shell_rows().is_empty() && !term.has_screen());
}
