//! **The gate that keeps `crawrad-ide` focused on presentation** — [ADR 0043].
//!
//! # Why this gate exists
//!
//! As documented in ADR 0043, `crawrad-ide` accumulated ~62,000 lines and 21 root files,
//! mixing UI composition with terminal logic, extension hosting, MCP protocol handling,
//! ACP agent communication, and project generation.
//!
//! This gate enforces four strict architectural invariants to ensure that:
//! 1. Non-visual crates never depend on `makepad-widgets`, neither directly nor transitively.
//! 2. No crate in the workspace depends on `crawrad-ide` (dependencies flow strictly inward).
//! 3. The root of `crates/crawrad-ide/src/` is an exact allowlist that only shrinks.
//! 4. The total line count of `crates/crawrad-ide/src/` (outside `test/`) is ratcheted down.
//! 5. Individual `.rs` files in `crates/crawrad-ide/src/` cannot exceed 1,500 lines (grandfathered files in an exact ratchet).
//!

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::path::{Path, PathBuf};

/// Crates authorized to declare `makepad-widgets` in their Cargo.toml.
///
/// Only crates providing graphical UI or visual runtime integration are permitted.
pub const ALLOWED_MAKEPAD_CRATES: &[&str] = &[
    "crawrad-ide",
    "makepad-code-editor",
    "crawrad-runtime-makepad",
];

/// The explicit allowlist of `.rs` files permitted in the root of `crates/crawrad-ide/src/`.
///
/// This list reflects the 21 baseline files measured on 28/09/2026.
/// Per ADR 0043, this list must EXACTLY match the root files: if any file is moved
/// or removed, it MUST be removed from this list in the same PR.
pub const ALLOWED_SHELL_ROOT_FILES: &[&str] = &["ide_app.rs", "main.rs"];

/// Maximum allowed source lines in `crates/crawrad-ide/src/` (outside `test/`).
///
/// Raised on 26/11/2026 from 33,065 to 33,451 (+386): the ACP diagnostic the owner asked
/// for ("I click there, it does nothing, it does not tell me anything, and it gives me no
/// option"). Only the SCREEN is here — `dialogs/acp_diagnostic.rs`, its rows and its five
/// buttons; the whole engine (the probes, the report and the action list) lives in
/// `crawrad_agent::acp_diagnostic`, and the chip/footer single verdict in
/// `crawrad_agent::acp_live::live_failure`. Also here: the Recent-projects limit row in
/// `dialogs/dsl/options_dialog.rs`, whose model is `crawrad_project::workspace`.
/// Tightened on 18/11/2026 to 33,343: the slash popup's keyboard paid for by table-driven
/// rows and shorter chat click chains.
/// Tightened on 17/11/2026 to 33,376: translating the shell's comments to English joined two
/// comment lines.
/// Previously tightened on 11/11/2026 at 32,054 lines: the code templates' Manage dialog.
/// Raised on 13/11/2026 at 32,327 lines: the New Component wizard — dialog shell in
/// `new_component`, rows in `project_dialogs`, model in `crawrad_project::new_component`; eighty-three
/// lines paid by moving layout notes to the shell layout notes.
/// Raised on 15/11/2026 to 33,172 lines (+15): the MCP drives the Toolbox filter
/// (`view.set_toolbox_filter`); its rows are built in `crawrad_designer::palette::to_json`.
/// Last tightened on 12/11/2026 at 32,042 lines: the Designer's language preview and `Run in a
/// language` — rows in `crawrad_actions::menu`, texts in `crawrad_designer::translations`;
/// fifty-two layout notes moved to the shell layout notes.
/// Before, on 11/11/2026 at 32,067 lines: the Designer bar's `Tab order` button; three layout
/// notes moved to the shell layout notes.
/// Before, on 11/11/2026 at 32,079 lines: the code templates — the shipped set and
/// their rows in `crawrad_insight::templates`, the user's file in `crawrad_project::code_templates`;
/// five layout notes moved to the shell layout notes.
/// Before, on 11/11/2026 at 32,091 lines: the Sizes tab — its toolbar, frames and
/// custom card live in `size_preview_view`, the model in `crawrad_designer::size_preview`.
/// Before, on 11/11/2026 at 32,103 lines: the bottom panels (Problems, Test output, Form check)
/// take the full card, and the Form check repaints after a layout load; one layout note moved to the spec.
/// Before, on 11/11/2026 at 32,115 lines: the pin's hover tip lives in
/// `form_check_view::FormCheckTip` and the pin hit-test in the canvas; five more theme design
/// notes moved to the shell layout notes.
/// Before, on 11/11/2026 at 32,135 lines: the form checker and its panel's state live
/// in `crawrad_designer::form_check*`, its drawing in `form_check_view` and the canvas; six theme
/// design notes moved to the shell layout notes.
/// Raised on 16/11/2026 from 33,249 to 33,388: the product is renamed CrawRAD; rustfmt split
/// lines that grew with the longer `crawrad_*` crate names. No new logic.
/// Raised on 16/11/2026 from 33,241 to 33,249: an installed IDE starts in its own folder, where
/// its fonts are (`main`, `tools/bundle/bundle.py`).
/// Raised on 16/11/2026 from 33,212 to 33,241: a web project's form is a white page in the
/// Designer (`sync_page_look`) with the WEB PAGE badge.
/// Raised on 16/11/2026 from 33,204 to 33,212: rustfmt split the Toolbox greying code over
/// more lines; no new logic.
/// Raised on 15/11/2026 from 33,176 to 33,204: a web project's Toolbox greys what cannot run
/// in the browser, with the reason as the tooltip (`IdeApp::hint_toolbox_row`).
/// Raised on 15/11/2026 from 33,172 to 33,176: the diff review bar and Tab/Esc follow the
/// shown source, not the form's `.crawform` tab (`IdeApp::reviewed_file`).
/// Before, on 11/11/2026 at 32,166 lines: the Tests panel's state lives in
/// `crawrad_project::test_run::TestPanel` and its drawing in `tests_panel_view`; the editor's
/// semantic/decoration readers moved to `CodeDocument`; two long layout notes moved to
/// the shell layout notes.
/// Before, on 11/11/2026 at 32,185 lines: the lists of `draw.rs` share
/// one `draw_rows!` frame, paying for the Run panic panel.
/// Before, on 11/11/2026 at 32,195 lines: dialogs bind their plain controls by
/// name through `crawrad_actions::dialog_fields` (the Build dialog's options, presets,
/// environment and tabs moved to `crawrad_project::build_fields`), paying for Project
/// Options › Log. Before, on 08/11/2026 at 32,230 lines: the double-tap test moved to
/// `crawrad_runtime_makepad::canvas::is_double_tap`, paying for the grids' design-time rows.
/// Before, on 31/10/2026 at 34,089 lines: the Items Editor's commands and field rules moved
/// to `crawrad_actions::items_editor`, its rows to `CrawradFieldRow`. Before, on 29/10/2026 at 34,129 lines: the class icon strip's cells and
/// pixels moved to `crawrad_project::icon_strip`. Before, on 03/10/2026 at
/// 36,906 lines: the Explorer's view model
/// (`crawrad_project::explorer`) joined its rows out of the shell, paying for the
/// editor's context menu and the menus' keyboard.
/// Before, at 33,323 lines: non-UI MCP server and tool dispatch logic moved to `crawrad-mcp`.
/// Lowered on 27/11/2026 from 33,063 to 32,794: the shell handed the REST of the MCP
/// dispatch back to `crawrad-mcp` — `mcp_host.rs` and its `project`, `designer`,
/// `editor` and `build_run` modules now only wire the IDE to the crate, and the
/// editor's buffer, footer and the IDE zoom had their long rationale blocks
/// condensed to what the code itself needs to say.
/// Ratchet rule: This threshold can ONLY DECREASE as code is extracted into crates.
/// The gate enforces equality: if lines decrease, the constant must be lowered in the same PR.
/// Raised on 27/11/2026 from 32,794 to 33,180, measured on this tree: the ACP
/// diagnostic dialog is a new 296-line module, and the three screens account for
/// the remaining 90. The ratchet normally only tightens; it rises here because the
/// shell genuinely gained a surface, not because something was moved into it.
/// Raised on 27/11/2026 from 33,454 to 33,480, measured on the tree this merge
/// produces, not taken from either side of it: 26 lines wiring the shell to the
/// strip of forms the host now holds. Opening a form calls `open_form` instead
/// of `set_doc`, so it joins the strip rather than replacing what was there; the
/// unsaved-work guard was narrowed to a RELOAD of the form in front, since a
/// different form no longer costs the first one; and `reacomodar` reads the
/// previous rectangle before it borrows the document, because that state moved
/// onto the form itself. 28 lines were added and 2 went dead - the shell's old
/// `rev_salva` and `form_anterior`, which only `clippy` noticed. Counting this
/// tree reports 33,480, and 33,454 + 26 is the same number. What a strip of
/// forms IS lives in `crawrad-host`; the shell holds the wiring.
/// The 44 lines are the drawing and the click, and only that. WHAT THE STRIP IS
/// went to `crawrad-host` instead - the order, the boundary between the two kinds,
/// which row is lit, and each tab's unsaved mark are `strip`, `strip_front` and
/// `strip_target` there, proved by four mutations. The shell hands over the loose
/// files it owns and draws the answer; it no longer subtracts an offset of its
/// own, which is the kind of arithmetic that drifts from what it describes.
///
/// 27/11/2026, +8: `File > Recent`, the submenu of recent projects. The shell
/// gained TEN lines and no logic - two hooks: it asks `menu::insert_recent_header`
/// where the row goes when it builds the File menu, and returns
/// `menu::recent_rows` when that submenu opens. Everything the feature KNOWS
/// lives elsewhere: the submenu's name, label, empty-state row and position are
/// pure functions in `crawrad-actions::menu`, and reading the list belongs to
/// `crawrad_project::workspace::recent_menu_items`, beside the `welcome_rows` it
/// is built from - so the menu and the Welcome page cannot drift into two names
/// for one project. A first draft had the reader and a five-line comment in the
/// shell, which cost 25; moving the reader to its data and the comment to its
/// note brought it to 8. Re-measured after the strip of tabs merged: this tree
/// reports 33,532, and 33,524 + 8 is the same number.
/// Raised to 33_536 on 28/11/2026 by FOUR lines, and they are not shell code: they
/// are the `#[cfg(test)] #[path = ...] mod` declaration that attaches the app-icon
/// tests to this crate. The tests themselves live under `test/`, which this count
/// excludes; a test in the shell crate cannot be reached without those four lines.
/// Measured both ways: 33_532 + 4 = 33_536, and `main.rs` went from 76 to 80 lines
/// while no other non-test file in the crate changed.
/// Raised to 33_585 on 28/11/2026 by 49 more lines in `dialogs/new_project.rs`,
/// and they are not shell code either: they are the one line under the Location
/// field becoming a FUNCTION (`location_phrase`), plus the field that remembers
/// why the chosen folder cannot take a project. That decision used to live inside
/// the draw, which is exactly why deleting the folder warning from it left the
/// whole suite green -- found by mutation, not by reading. The writability check
/// itself is in `crawrad-project`, which this count does not reach, and the new
/// tests are under `test/`, which it excludes.
/// Measured on the tree this merge produces, not taken from either side of it:
/// 33_536 + 49 = 33_585, and `git diff --stat` on the crate reports 67 insertions
/// against 18 deletions in that one non-test file, with nothing else outside
/// `test/` changed.
/// Raised to 33_589 on 28/11/2026 by the four lines that register
/// `test/mcp_descriptions/test.rs` in `main.rs` — a `#[cfg(test)]`, a `#[path]`,
/// a `mod` and the blank line before them. The test itself is under `test/` and
/// does not count; only its registration does, the same shape that took the
/// ratchet from 33_532 to 33_536. No shell logic was added: the fixes in this
/// change are in `crawrad-mcp`, which this ratchet does not reach.
///
/// Measured by the gate itself rather than counted by hand: it reported
/// "Current lines (excluding test/): 33589" against the old limit, which is
/// 33_585 + 4.
/// Both halves of this number have a story. The build dialog pushed it UP to
/// 33_695 (a new shell file for the dialog's chrome). The tab unification then
/// pulled it DOWN: a form's unit stopped becoming a second document tab, so the
/// duplicated open path went away, and the rule that decides whether a path
/// belongs to a form module moved into `crawrad-project`, which this count does
/// not reach.
/// Measured by the gate itself, never counted by hand -- hand counts were wrong
/// twice. The gate prints the true figure when it refuses the old one.
/// Raised to 33_720 on 30/11/2026 by moving the centred Run dialog inside the
/// window's own ground and silencing the corner card while a Run is in flight.
/// Two lines: the dialog was mounted as a SIBLING of `body` and so never drew,
/// and `bombear` now refreshes it once per pump, before its early return, which
/// is what animates the bar -- the four existing call sites are event-driven and
/// cannot do that. The decision of WHAT the dialog says stays in
/// `crawrad-project`, untouched by this branch.
/// Measured by the gate itself on the merged tree: it refused 33_718 and printed
/// 33_720.
/// Corrected to 33_725 on 30/11/2026. The number 33_720 was measured honestly,
/// but on a tree that stopped existing before it landed: the build-dialog branch
/// merged main, then #31 merged into main, and only then was the branch
/// measured -- so the figure never included #31's six-line, one-deletion comment
/// in `ide_app/editor/complete.rs`, which is exactly the five-line excess the
/// gate reported on main afterwards. Nothing grew that was not already
/// reviewed; the count simply described an older main.
/// The lesson is in the ORDER, not in the number: when several branches are
/// merged in sequence, each one's ratchet must be measured against the main it
/// will actually land on, re-measured after every merge that precedes it.
/// Measured by the gate itself on main at 27d8668: it refused 33_720 and
/// printed 33_725.
/// Raised to 33_737 on 30/11/2026 by routing a failed Run's errors to the panel
/// built for them. The Problems panel, its `Errors`/`Warnings`/`Full output`
/// tabs and its `Filter::Output` all already existed, and sat empty saying "No
/// problems" while a Run had just failed -- the defect was routing, not
/// presentation. The shell's share is only that routing: `build.rs` reveals the
/// panel after a failed Run, and `dialogs/build.rs` answers `Show output` with
/// the panel instead of the Build dialog, which belongs to Build. The substance
/// went to `crawrad-project/src/diagnostics_model.rs`, which this count does not
/// reach: cargo's own plain `error:` lines, carrying no file and no line, now
/// become diagnostics with their `Caused by:` continuation attached, and that is
/// tested without a window.
/// Re-measured on 30/11/2026 after main reached 1d4cb50 (33_725): this branch
/// adds twelve lines to it, so the figure stands at 33_737 for a second,
/// independent reason. Measured by the gate itself on this branch, on top of
/// main: it refused 33_720 and printed 33_737.
/// Tightened to 33_734 on 03/12/2026 (-3): `run.stop` and duplicate-launch guards
/// now cover `AppRun` as well as `RunSlot` (issue #54), paid for by delegating
/// `project.build` and workspace-root project tool dispatch in `mcp_host.rs` to
/// `crawrad-mcp` (`run_tool::dispatch_build` and `project_tool::dispatch_workspace`).
/// Measured by the gate itself: it refused 33_737 and printed 33_734.
/// Raised to 33_747 on 03/12/2026 (+13): wiring `SPLASH_PRODUCT` (the shipped
/// binary's own `CARGO_PKG_VERSION`, `CARGO_PKG_AUTHORS`, and `CARGO_PKG_LICENSE`)
/// into `crawrad_splash::open` and registering `test/splash/test.rs` in `main.rs`
/// (issue #56). No shell logic was added; all splash formatting and layout live in
/// `crawrad-splash`. Measured by the gate itself: it refused 33_734 and printed 33_747.
/// Raised to 33_751 on 03/12/2026 (+4): the IDE binary became a `windows`
/// subsystem binary in EVERY profile and now calls
/// `crawrad_os::console::attach_to_parent` at startup (issues #56 and #107).
/// A debug console was a visible top-level window of this process, so the
/// splash took it for the application it covers and closed before painting --
/// the splash was invisible in every debug build. The explanation lives in
/// `crawrad-os/src/console.rs`, not here: a first draft cost 15 shell lines of
/// comment, and moving the reasoning to the module it describes brought it
/// back to 4. Measured by the gate itself: it refused 33_747 and printed
/// 33_751.
/// Raised to 33_781 on 03/12/2026 (+30): `Live::stage_the_designer` puts the
/// IDE where the gesture belongs before performing it -- Design for every
/// design mutation, and the Palette, filtered to the class, when a component is
/// placed (issue #52). It cannot live outside the shell: all three seams it
/// uses (`show_center`, `aplicar_arranjo`, `set_toolbox_filter`) are `IdeApp`
/// methods. A first draft cost 55 lines; the reasoning moved to
/// `.crawrad/notes/ide-app-mcp-host-designer-stage-the-designer.md`, which is
/// where it belongs, and what is left is the code itself. Measured by the gate:
/// it refused 33_751 and printed 33_781.
/// Tightened to 33_779 on 03/12/2026 (-2): `IdeApp::rename_handler_in_code`
/// wires `Effect::handler_rename` so `event.rename` reaches the user's file and
/// open editor immediately, paid for by moving handler-landing lookup into
/// `crawrad-project::source::find_handler_landing`, designer-file resolution
/// and inherited-base unit lookup into `crawrad-host::HostModel`, and
/// handler-rename execution into `crawrad-codegen`/`crawrad-host`.
/// Measured by the gate itself: it refused 33_781 and printed 33_779.
/// Raised to 33_979 on 07/12/2026 (+200) by the **Run on which platform?**
/// dialog, the shell's share of the multi-platform project type (#182). What
/// is here is chrome and wiring, and nothing else: the dialog's `live_design!`
/// block with its three buttons, the token for its body height and for the
/// button that has to hold the word "WebAssembly", the state field that says
/// it is on screen, its draw and its answer, and the `FileEffect::Run` arm
/// that asks before running.
/// Every DECISION went to `crawrad-project`, which this count does not reach,
/// and each one is tested there without a window: `platforms::must_ask` (more
/// than one family declared and no answer that still stands),
/// `chosen_family` (the remembered answer, or the first family declared),
/// `remember_family` and `remember_by_key` (which refuse a platform the
/// project does not build for, by name), and `question_for` (what the dialog
/// says). The first draft had the word-to-family parsing, the question's
/// wording and the Run's platform fork in the shell; moving them down took
/// this from 227 lines to 200, and sharing `cargo_root_and_member` between
/// `alvo_do_cargo` and `active_member_folder` took out the copy of its body
/// that the first draft had made.
/// Measured by the gate itself, never counted by hand: it refused 33_779 and
/// printed 33_979.
/// Raised to 34_370 on 07/12/2026 (+391) by the chrome that DRAWS itself
/// (#181): fifty-eight buttons and marks stopped writing a character of
/// `codicon.ttf` and started drawing from the icon strip.
///
/// Every line of it is chrome, and the shape is forced by Makepad, not
/// chosen: a `Button` cannot hold a child, and a texture can only be bound
/// on a `View`. So an icon button becomes an overlay -- the button
/// underneath, the drawing over it -- which is four lines where a button
/// that wrote text was one. Fifty-eight of those is the number.
///
/// What was done before accepting it: the inner button FILLS the overlay, so
/// an instance states its size once instead of twice (-16); the face is one
/// shared template instead of a nested view per overlay (-26); and the three
/// values the shader needs are written in a single place (`chrome_into`),
/// called by a method when `self` is at hand and by a free function when a
/// draw loop already borrows it.
///
/// Nothing was gained in exchange yet, and that is honest: the deletions
/// come at the END of this migration, when the last widget leaves the font
/// -- the theme's icon-font tokens, the `CRAWRAD_FONT_ICONS` text styles,
/// and `Chrome::glyph` itself, which lives in `crawrad-project` and this
/// count does not reach. Two widgets still hold the font and both are
/// written down where they are: the editor tab's X, whose alpha follows the
/// button's own hover, and the rows whose mark comes from
/// `inspector::icon`, a second set of codicon code points.
///
/// Measured by the gate itself: it refused 33_979 and printed 34_370.
/// Raised to 34_400 on 07/12/2026 (+30) by Export and Import of an editor
/// colour scheme (#164): two buttons in the Options DSL and the arm that
/// answers them.
///
/// The first draft put 71 lines here -- the file dialog, the write, the
/// read and the phrasing of every failure. All of it went down to
/// `crawrad_project::color_scheme_file`, including the DIALOG: the shell's
/// share of a feature like this is a button, and `crawrad_runtime` already
/// owns the picker. What is left is the click, the call and the status
/// line, which is the shape the ratchet exists to force.
/// Measured by the gate itself: it refused 34_370 and printed 34_400.
/// Raised to 34_405 on 08/12/2026 (+5) by the terminal panel RUNNING the
/// command it is given (#168). What stood there appended
/// `[Process completed with exit code 0]` and executed nothing: a person
/// could type `cargo build`, read success, and believe it.
///
/// Five lines, because everything but the click went down: `run_once`, the
/// per-shell flags and the transcript's shape all live in
/// `crawrad-terminal`, where they are read in a test instead of on a
/// screen. The shell reads the session's shell and folder, calls, and
/// pastes what comes back.
/// Measured by the gate itself on the merged tree: it refused 34_400 and
/// printed 34_405.
/// Raised to 34_549 on 08/12/2026 (+144) by the END of the icon migration
/// (#194): the editor tab's X, the debugger's rows, the Inspector's four
/// row icons, the rail's destinations and the dialogs' warnings all stopped
/// writing a character of a font. **`Chrome::glyph` is deleted**, and with
/// it the four tests that existed only to ask whether a code point was in
/// `codicon.ttf`.
///
/// The savings were taken first, and they are real: `chrome_into` takes the
/// brush as ONE value instead of two, `chrome_or_hide` is the five places
/// that drew-or-hid, `chrome_on_button` is the path from an item to its
/// drawing, and `CrawradDrawnOver` is the overlay every drawn button
/// derives from. Without them this would have been past 200.
///
/// What is left is the overlay itself, and that shape is Makepad's, not a
/// choice: a `Button` cannot hold a child and a texture binds only on a
/// `View`.
///
/// **The font file is still in the repository**, and the reason is written
/// in `test/ide_app/icon.rs`: the completion list's and the breadcrumb's
/// marks live in `crawrad-insight` as code points of that font. They are
/// the last thing that needs it.
/// Measured by the gate itself on the merged tree: it refused 34_405 and
/// printed 34_549.
/// Raised to 34_568 on 08/12/2026 (+19) by the terminal panel showing a
/// LIVE shell (#168): the tab opens a pty instead of a dead buffer, the
/// input bar types into the shell that is already running, and the screen
/// follows what that shell writes.
///
/// Nineteen lines, and the pty is not among them: the shell, the parser,
/// the grid and the map of which tab owns which shell all live in
/// `crawrad-terminal`, driven by tests against a real shell. What is here
/// is the refresh -- and it only writes when the screen CHANGED, because
/// setting the same text every frame would ask Makepad to redraw for ever
/// and an idle terminal would cost a core.
/// Measured by the gate itself on the merged tree: it refused 34_549 and
/// printed 34_568.
///
/// Raised to 34_574 on 08/12/2026 (+6) by the browser Run showing its steps
/// (#159). The Run card knew only what cargo said, and a browser Run is
/// four steps of which three are silent in cargo's voice: install the
/// target, build, package the page, start the server. It showed
/// `Running demo...` for the whole trip.
///
/// Six lines, and five of them are the window drawing: the card is written
/// by the task that does the work, in `crawrad_project::web_run`, and the
/// window ADOPTS it. The decision of where a card from elsewhere goes moved
/// down too (`BuildState::adopt`), which is what took the first draft from
/// eleven lines to six.
/// Measured by the gate itself on the merged tree: it refused 34_568 and
/// printed 34_574.
///
/// LOWERED to 34_544 on 08/12/2026 (-30) by every build installing the
/// target it needs (#158), which is the rest of that issue after the
/// browser Run.
///
/// It went DOWN while gaining a feature, and that is the whole point of the
/// shape this ratchet exists to force. Three places in the window wrote the
/// same eleven lines -- take the call, make the progress command, stream it,
/// encode each line for the card, answer the task -- and they are one line
/// each now (`crawrad_project::build_run::into_card`). The install of a
/// missing target went into that one place, so a Build, a Check, a Run and
/// the whole workspace all got it without a line here.
///
/// What it replaces: a cross build on a machine without the target died in
/// `error[E0463]: can't find crate for 'std'`, a true sentence about
/// nothing the person did.
/// Measured by the gate itself on the merged tree: it refused 34_574 and
/// printed 34_544.
///
/// Raised to 34_649 (+8) the same day by what LOOKING at the panel found.
/// It opened blank and sideways, and the DSL gate had passed: that gate
/// proves a panel instantiates, which is not the same as a panel working,
/// and nothing automatic can prove the second.
///
/// Eight lines, two defects. The dock template had no `flow: Down`, so the
/// body sat BESIDE the header instead of under it. And the panel painted at
/// startup, when its tab does not exist yet, and never again -- it paints
/// when it is SHOWN now.
/// Measured by the gate itself on the merged tree: it refused 34_544 and
/// printed 34_649.
///
/// Raised to 34_559 on 08/12/2026 (+15) by the IDE drawing its icons again.
///
/// Every drawn icon in the chrome was INVISIBLE -- the whole activity rail
/// and the whole toolbar -- from the day #194 landed until the owner asked
/// why the IDE had no icons. An `Overlay` paints its children in the order
/// they are declared, and `CrawradDrawnOver` declared the drawing itself:
/// every shape derived from it added its button afterwards and so painted
/// the button OVER its own icon.
///
/// Fifteen lines: the frame declares BOTH layers in painting order -- the
/// empty one underneath first -- so a derived shape replaces the one
/// underneath and keeps the order, and the reason is written where the next
/// person will put a button in the wrong place.
/// Measured by the gate itself on the merged tree: it refused 34_544 and
/// printed 34_559.
///
/// Raised to 34_581 on 08/12/2026 (+22) by the icons being the SIZE of
/// icons. Once they were visible again the owner said, three times and
/// with his reference beside them, that they were far too small -- and they
/// were: 12 px of ink inside a 36 px rail button, a third of it, where the
/// reference fills about half of a wider rail.
///
/// The rail button went to 44 and the drawing to 28, because the right
/// ratio at the wrong size is still the wrong size, and the strip's cell
/// grew with it (`crawrad_ir::icon::CELL`), which is what keeps a 28 px
/// icon sharp: the grid the drawings are AUTHORED on is still 16, and the
/// two numbers are apart now.
///
/// The captioned buttons had a magic 32 for the room beside the word --
/// 9 + 16 + 7, true only while an icon was 16 wide -- and the hammer landed
/// on top of "Build". It is written as that sum now, so the next size
/// change moves the word with it.
/// Measured by the gate itself on the merged tree: it refused 34_559 and
/// printed 34_581.
///
/// Raised to 34_597 on 08/12/2026 (+16) by the rail having a size of its
/// OWN. One size for every drawn icon was the mistake behind the round
/// before this one: it bloated the top of the IDE and still left the side
/// flat, which is exactly what the owner said when he saw it.
///
/// The numbers are the reference's, measured and not chosen: a title-bar
/// action there is 16 px, and the activity bar is 48 px wide with a 24 px
/// icon. Our ink is 75% of its box, so 20 and 28 give the same 15 and 22.
/// Measured by the gate itself on the merged tree: it refused 34_581 and
/// printed 34_597.
///
/// Raised to 34_605 on 08/12/2026 (+8) by the last two readings of the same
/// eye. The rail went one step up, 28 to 32, which is 24 px of ink -- the
/// reference's own rail icon, and a difference he could see on a phone.
///
/// And the button target went BACK to 26. It had gone to 30 while the
/// drawing was 28, and the drawing is 20 again -- but the headers that use
/// that target had grown with it, and the band on the RIGHT of the window
/// stood taller than the one on the left. A button raised for a size that
/// no longer exists is a band out of line.
/// Measured by the gate itself on the merged tree: it refused 34_649 and
/// printed 34_710.
///
/// Raised to 34_721 on 08/12/2026 (+11) by the rail being centred and the
/// gear belonging to it.
///
/// The column is 48 and the button was 52 -- 48 plus a margin on each side
/// -- so four pixels went off the right edge: the icons looked glued to the
/// right with a gap on the left, and the owner photographed exactly that.
/// The button IS the column now, with the drawing centred in it.
///
/// The gear at the foot had a margin of its own and the ORDINARY icon size,
/// so it sat smaller than everything above it and clipped. It is the rail's
/// size now, with the rail's margins.
/// Measured by the gate itself on the merged tree: it refused 34_710 and
/// printed 34_721.
///
/// Raised to 34_733 on 08/12/2026 (+12), and the first of these lines is a
/// correction: the commit before this one SAID the rail button was the
/// column and the file never carried it -- the change was lost in a branch
/// shuffle and the message went out anyway. The owner saw the same defect
/// in the same place and said so again, which is the only reason it did not
/// ship.
///
/// The button is 44 inside a 48 column with 2 of air on each side. It was
/// 48 WITH a margin of 2 beside it, 52 in a column of 48, so four pixels
/// went off the right edge and only the right-hand side paid.
///
/// **And the selected destination keeps the frame the mouse draws.** It
/// appeared under the cursor and vanished on the click that selected it, so
/// nothing on the rail said where you were -- the owner had to open a panel
/// to find out which one was open.
/// Measured by the gate itself on the merged tree: it refused 34_721 and
/// printed 34_733.
///
/// Raised to 34_769 on 09/12/2026 (+36) by the Commit button offering the
/// ways the owner's reference shows: one button, a chevron beside it, and
/// four rows -- Commit, Commit (Amend), Commit & Push, Commit & Sync.
///
/// Fourteen lines, and none of them decide anything: which rows there are,
/// which can be pressed, what each warns and what each does all come from
/// `crawrad_host::source_control::CommitWay`. The two that are not wired
/// refuse out loud, naming the brick that will wire them, because a menu
/// row that silently does nothing is worse than one that says why.
/// Measured by the gate itself on the merged tree: it refused 34_733 and
/// printed 34_769.
///
/// Raised to 34_798 on 09/12/2026 (+29) by a click on a Source Control row
/// opening the CHANGE instead of the plain file: the commit on the left,
/// the working file on the right.
///
/// Twenty-nine lines, and all of them are glue. The diff, the block
/// navigation, the restore and the drawn rows are the ones the local History
/// already proved; the seam is `HistorySession::with_commit`, in
/// `crawrad-host`, which puts the committed text in front of the local
/// copies as one more side. A second diff screen for git would have been
/// the alternative, and it would have drifted from this one.
/// Measured by the gate itself on the merged tree: it refused 34_769 and
/// printed 34_798.
///
/// Raised to 34_832 on 09/12/2026 (+34) by the branch menu: the branch name
/// in the panel's head is the button that opens it, the box above the rows
/// both filters what is there and names what is not, and a row moves to its
/// branch.
///
/// Thirty-four lines, and all of them glue again: which branches there are,
/// which row is the one we are on, what the rows had no room for, and what
/// every gesture does come from `crawrad_host::source_control`. The reason
/// the IDE's share is this big at all is the change bars: on another branch
/// every bar was measured against another commit, so they are all read from
/// git again -- the same thing a commit already does here.
/// Measured by the gate itself on the merged tree: it refused 34_798 and
/// printed 34_832.
///
/// Raised to 34_850 on 09/12/2026 (+18) by Pull, Push and Sync standing on
/// their own: the indicator that says how far the branch is from its
/// upstream is the button that opens them, and `push` publishes a branch the
/// remote has never seen instead of being refused by git.
///
/// Eighteen lines, the smallest brick of the three, and glue like the
/// others: which ways there are, why a way is refused, and where to publish
/// to all come from `crawrad_host::source_control`. The shell's share is the
/// change bars again -- a pull can move the commit the bars were measured
/// against, so they are read from git afresh.
/// Measured by the gate itself: it refused 34_832 and printed 34_850.
///
/// Raised to 34_854 on 09/12/2026 (+4) by the IDE sweeping its own desktop
/// file out of the person's repository when a project opens. Four lines,
/// and all of them a single call and the paragraph saying why it runs
/// before the setting is consulted: whoever turned desktop saving off must
/// still get their repository back. The move itself is in `crawrad-project`.
/// Measured by the gate itself: it refused 34_850 and printed 34_854.
///
/// LOWERED to 34_851 on 09/12/2026 (-3): the hand-kept list of which panels
/// have a close button went away. It had gone stale -- Source Control was
/// missing from it, so that panel's X was an empty square that also did
/// nothing when pressed -- and the loops now walk every panel, because a
/// panel without the button answers with an empty widget. Three lines
/// fewer, and a whole class of defect with them.
/// Measured by the gate itself: it refused 34_854 and printed 34_851.
///
/// Raised to 34_871 on 09/12/2026 (+20) by the footer's drawn icons getting
/// a size of their own. They were drawn at the FONT's size, which made them
/// specks beside the words -- the owner's eye, comparing our status bar with
/// the reference's: "icons MUITO pequenos, e daí não representam nada
/// visualmente". Measured on the running IDE: 10 px of mark against 9 px of
/// text, where the reference runs about 1.35 to 1. The twenty lines are the
/// new token and the paragraphs that say what was measured and why the
/// number is not the font's.
/// Measured by the gate itself: it refused 34_851 and printed 34_871.
///
/// Raised to 34_900 on 09/12/2026 (+29) by the activity rail switching
/// panels again. It had stopped: a destination became a drawing laid over a
/// button (#194), because a Button cannot hold a child, and the handler went
/// on asking the list item to BE the button -- which answers "not clicked"
/// for ever. Nobody noticed, because `view.show_panel` reaches the same
/// place by another road and that is the road the tests drive. The owner
/// found it with the mouse.
///
/// The lines are the fix itself, the paragraph beside it, and the rail's
/// memory of which panel it put in front -- so clicking the panel you are
/// on closes it and clicking another goes to it, instead of toggling on a
/// question the dock's bookkeeping answers wrongly.
/// Measured by the gate itself: it refused 34_871 and printed 34_904.
///
/// Raised to 34_941 on 09/12/2026 (+37) by Publish as a Static Folder
/// (#156): a web project writes its page into `<project>/publish`, ready
/// for any static host, with nothing of ours running in the middle.
///
/// The shell's share is the three refusals and WHERE the folder goes --
/// `publish` beside the project's source, and not `target/`, which
/// `cargo clean` empties. Everything else is `crawrad_project::web_run`,
/// including the rule that decides whether a folder may be emptied at all.
/// Measured by the gate itself: it refused 34_904 and printed 34_941.
///
/// Raised to 34_968 on 09/12/2026 (+27) by live reload for the browser
/// (#155): a save with a page already up builds again and the page reloads
/// itself, without the person stopping and starting the Run.
///
/// The shell's share is one call at each of the two save doors -- a form
/// and a code file -- and the paragraph saying why the sentence is ADDED to
/// the save's own rather than replacing it. The reload is not ours at all:
/// `auto_reload.js` ships with Makepad, the served page carries it, and it
/// long-polls a `/$watch` that `crawrad_project::web_run` answers.
/// Measured by the gate itself: it refused 34_941 and printed 34_968.
///
/// And 34_980 the same day (+6) for the splash reporting the IDE's own
/// opening, and then naming the long wait (#221). The three steps the bar
/// showed take under 3 ms TOGETHER -- 2.0, 0.6 and 0.1 -- and it then sat
/// on the last of them for most of a minute, waiting for the UI framework's
/// own start, which reports nothing until the shaders begin. The owner
/// killed the IDE over it, and so did I, three times.
/// Measured by the gate itself after both.
/// And 35_000 on 09/12/2026 (+20) by the terminal's Stop (#200): the panel
/// could start a `cargo run` and had no way to stop it, which the issue calls
/// a defect rather than a missing feature. The shell's share is the drawn
/// button in the header, the line that paints its icon, and the handler that
/// reads it and says so when the tab runs nothing. The interrupt itself is
/// not here -- it is in `crawrad-terminal`, and the Windows half of it in
/// `crawrad-os`, where every `unsafe` of this workspace lives.
/// Measured by the gate itself: it refused 34_980 and printed 35_000.
///
/// And **34_959 on 10/12/2026 (-41)**, which is the first time this number
/// came DOWN without a feature paying for it. The ACP diagnostic dialog kept
/// five pure functions -- the status mark, a check as a line, the report's
/// lines, its action labels, and whether the chip opens the diagnostic -- all
/// of them over `crawrad-agent`'s own types, none of them touching `Cx`, a
/// widget or `IdeApp`. They are now methods on those types, so the report
/// describes itself and the shell only draws what it is handed. The three
/// tests came with them: nothing in them needed a window.
/// Measured by the gate itself: it refused 35_000 and printed 34_959.
/// Tightened to 34_953 on 10/12/2026 (-6): the splash now says where CrawRAD
/// lives, which cost the shell one line in `SPLASH_PRODUCT` (`CARGO_PKG_HOMEPAGE`,
/// from the workspace manifest, so the address is written once). Paid for by
/// moving `to_center_view` out of `ide_app/source.rs`: a pure `match` between
/// two types that are BOTH outside the shell, now on `crawrad_host::ViewCenter`,
/// beside the type it maps from. Measured by the gate itself: it refused 34_959
/// and printed 34_953.
/// Tightened to 34_951 on 10/12/2026 (-2): the About box arrived -- the dialog
/// wiring, its state, its key, its DSL and `ABOUT` -- and cost the shell 74
/// lines. Paid, and then some: `open_file_in_system` went to
/// `crawrad_os::process::open_in_system` (it is the crate that knows how to
/// start a program on each system), and `location_phrase`, `folder_refusal`
/// and `install_folder` went to `crawrad_project::workspace` (they decide
/// about a PROJECT, not about a window). The box's own facts never entered
/// the shell at all: `crawrad_project::about` works them out and
/// `makepad_code_editor::about_view` paints them. Measured by the gate
/// itself: it refused 34_953 and printed 34_947. The DSL needs its own
/// `use makepad_code_editor::about_view::*;` -- Makepad fails to find a widget
/// SILENTLY, and only the shell's DSL probe says so -- and the shell does not
/// reshape the facts either: `About::rows` gives the pairs a view takes.
/// Tightened to 34_942 on 10/12/2026 (-5): the About box got the crab, which
/// the shell hands over (`makepad-code-editor` carries no CrawRAD resources).
/// Paid by moving `menu::rows` into the test file that is its only caller: it
/// sat in `ide_app/menu.rs` behind a `#[cfg(test)]`, costing the ratchet for
/// code no shipped build contains. Measured by the gate: it refused 34_947
/// and printed 34_942.
/// Tightened to 34_941 on 10/12/2026 (-1): the chat chooses which ACP agent
/// works now, and the registry card only installs or removes. Paid in full
/// by keeping the new list OUT of the shell -- it is `AgentChoiceView` in
/// `makepad-code-editor`, as the About box is -- and by moving two more
/// `#[cfg(test)]` helpers into the test files that are their only callers.
/// The shell ends a line SMALLER than it started, with a feature added.
/// Tightened to 34_665 on 10/12/2026 (-276): EVERY option hangs off the
/// "+". The chat's agent list, the model chip and the effort chip each used
/// to open something of their own; now one item on that menu opens one
/// pop-up that changes the agent, the model and the level. The owner: "se
/// focar tudo no mais, pronto, todo mundo já vai saber que o mais serve
/// para todo tipo de opção". Out with them went a two-level Options page,
/// an "Agent in use" card, a portal link, the MCP Servers dialog nothing
/// could open, and a popup with a SLOT PER MODEL that ran out at sixteen.
/// The shell is 276 lines lighter WITH a dialog added.
// Lowered on 16/12/2026 (-9): #157 part 2 (Run on button/menu, Mobile Run, Device log
// panel, and Android in Environment Check) paid for by moving `build_report::from_outcome`,
// `build_report::non_run_status`, `BuildState::console_text`, `document::status_bar_json`,
// `menu::inspector_picker_rows`, `translations::banner_for`, `canvas::on_center_divider`, and
// table-driven Explorer row clicks out of the shell.
pub const MAX_SHELL_SOURCE_LINES: usize = 34_231;

/// Maximum allowed lines for any individual `.rs` file in `crates/crawrad-ide/src/` (outside `test/`).
///
/// Files exceeding this ceiling must be grandfathered in `SHELL_FILE_LINE_EXCEPTIONS` with their exact line counts.
pub const MAX_SHELL_FILE_LINES: usize = 1_500;

/// Grandfathered files in `crates/crawrad-ide/src/` (outside `test/`) that exceed `MAX_SHELL_FILE_LINES`.
///
/// Ratchet rules:
/// - Each entry records the exact measured line count.
/// - The gate enforces equality: if a file shrinks, its constant must be lowered in the same PR.
/// - If a file grows, the gate fails.
/// - When a file drops to <= `MAX_SHELL_FILE_LINES`, it must be removed from this list.
pub const SHELL_FILE_LINE_EXCEPTIONS: &[(&str, usize)] = &[];

/// Violation reported when a non-UI crate depends on `makepad-widgets`, directly or transitively.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct MakepadDependencyViolation {
    pub crate_name: String,
    pub path_or_manifest: String,
    pub is_transitive: bool,
}

/// Violation reported when a crate declares a dependency on `crawrad-ide`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct ShellDependencyViolation {
    pub crate_name: String,
    pub cargo_toml_path: String,
}

/// Discrepancy reported when files in the root of `crawrad-ide/src/` don't match the exact allowlist.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ShellRootMismatch {
    pub unexpected_files: Vec<String>,
    pub missing_files: Vec<String>,
}

/// Violation reported when the shell line count differs from the ratchet.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LineRatchetMismatch {
    Exceeded { actual: usize, max_allowed: usize },
    Shrank { actual: usize, max_allowed: usize },
}

/// Discrepancy reported when an individual file in `crates/crawrad-ide/src/` violates line ceilings.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ShellFileLineMismatch {
    /// A file not in the exception list exceeds `MAX_SHELL_FILE_LINES`.
    UnregisteredFileExceeded {
        file: String,
        actual: usize,
        max_allowed: usize,
    },
    /// A grandfathered file in the exception list grew beyond its recorded limit.
    ExceptionExceeded {
        file: String,
        actual: usize,
        expected: usize,
    },
    /// A grandfathered file in the exception list shrank — ratchet must be tightened.
    ExceptionShrank {
        file: String,
        actual: usize,
        expected: usize,
    },
    /// An entry in the exception list does not match any file on disk.
    MissingFile { file: String },
}

/// Maximum allowed references to `IdeApp` inside `crates/crawrad-ide/src/ide_app/mcp_host.rs`
/// and any submodules in `crates/crawrad-ide/src/ide_app/mcp_host/**/*.rs`.
///
/// Baseline measured on 29/09/2026: 36 references (ADR 0044, phase 0 of 8).
///
/// # Ratchet Rules
/// - This threshold can ONLY DECREASE as MCP logic migrates to `crawrad-host`.
/// - ONLY references to `IdeApp` replaced by calls to `crawrad-host` count as a valid decrease.
/// - Moving MCP code to other files in `crawrad-ide` is strictly forbidden and does NOT constitute decoupling.
/// - Every PR that lowers this constant must demonstrate in its description the before and after of each migrated snippet.
/// - The gate enforces equality: if references decrease legitimately, the constant must be lowered in the same PR.
/// - In phase 8, `mcp_host.rs` will be deleted from `crawrad-ide` (no longer exists) and `crawrad-mcp` will have 0 `IdeApp` references.
/// - Phase 3 review (30/09/2026): migrated tools (editor.get_active_file, editor.get_selection,
///   editor.list_open_files, project.get_tree, project.get_dependencies, project.add_dependency,
///   build.check, build.build, build.get_diagnostics, run.start, project.build) to &HostModel.
pub const MAX_MCP_HOST_IDEAPP_REFS: usize = 17;

/// Maximum allowed references to `IdeApp` inside `crates/crawrad-extension-host/src/**/*.rs`.
///
/// Baseline measured on 29/09/2026: 0 references (ADR 0044, phase 0 of 8).
/// Ratchet rule: This threshold can ONLY DECREASE (or stay at 0).
/// Extension-host must never acquire `IdeApp` dependencies.
pub const MAX_EXTENSION_HOST_IDEAPP_REFS: usize = 0;

/// Violation reported when `IdeApp` reference counts exceed the ratchet or required paths are missing.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum IdeAppRatchetMismatch {
    /// A required source path is missing, unreadable, or contains no `.rs` files.
    PathMissing { path: String, reason: String },
    /// The actual count is greater than the ratchet — coupling increased.
    Exceeded {
        file: String,
        actual: usize,
        max_allowed: usize,
    },
    /// The actual count is less than the ratchet — it MUST be lowered in the same PR.
    Shrank {
        file: String,
        actual: usize,
        max_allowed: usize,
    },
}

/// Counts occurrences of the literal text `IdeApp` in a single source file.
/// Returns an error if reading the file fails.
pub fn count_ideapp_refs_in_file(path: &Path) -> Result<usize, std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    Ok(content.matches("IdeApp").count())
}

/// Recursively counts occurrences of `IdeApp` across all `.rs` files under a directory tree.
/// Returns `Ok((total_ideapp_refs, total_rs_files_seen))`.
/// Returns an error if reading the directory fails.
pub fn count_ideapp_refs_in_dir(dir: &Path) -> Result<(usize, usize), std::io::Error> {
    let mut total_refs = 0;
    let mut rs_files = 0;
    count_ideapp_refs_in_dir_recursive(dir, &mut total_refs, &mut rs_files)?;
    Ok((total_refs, rs_files))
}

fn count_ideapp_refs_in_dir_recursive(
    dir: &Path,
    total_refs: &mut usize,
    rs_files: &mut usize,
) -> Result<(), std::io::Error> {
    let entries = std::fs::read_dir(dir)?;
    for entry in entries {
        let entry = entry?;
        let p = entry.path();
        if p.is_dir() {
            count_ideapp_refs_in_dir_recursive(&p, total_refs, rs_files)?;
        } else if p.is_file() && p.extension().is_some_and(|ext| ext == "rs") {
            *rs_files += 1;
            let content = std::fs::read_to_string(&p)?;
            *total_refs += content.matches("IdeApp").count();
        }
    }
    Ok(())
}

/// Counts occurrences of `IdeApp` across the entire MCP host tree:
/// `shell_src_dir/ide_app/mcp_host.rs` PLUS any `.rs` files under `shell_src_dir/ide_app/mcp_host/**`.
///
/// Fails with an error message if `mcp_host.rs` does not exist or is unreadable.
pub fn count_mcp_ideapp_tree(shell_src_dir: &Path) -> Result<usize, String> {
    let mcp_file = shell_src_dir.join("ide_app").join("mcp_host.rs");
    if !mcp_file.is_file() {
        return Err(format!(
            "File `{}` not found. The path has changed or the file was moved. If the file was moved or renamed, update the ratchet target path in this PR.",
            mcp_file.display().to_string().replace('\\', "/")
        ));
    }

    let mut total = count_ideapp_refs_in_file(&mcp_file).map_err(|e| {
        format!(
            "Failed to read `{}`: {e}",
            mcp_file.display().to_string().replace('\\', "/")
        )
    })?;

    let mcp_dir = shell_src_dir.join("ide_app").join("mcp_host");
    if mcp_dir.is_dir() {
        let (dir_refs, _) = count_ideapp_refs_in_dir(&mcp_dir).map_err(|e| {
            format!(
                "Failed to read directory `{}`: {e}",
                mcp_dir.display().to_string().replace('\\', "/")
            )
        })?;
        total += dir_refs;
    }

    Ok(total)
}

/// Counts occurrences of `IdeApp` across `crates/crawrad-extension-host/src/**/*.rs`.
///
/// Fails with an error message if the directory does not exist, cannot be read, or contains 0 `.rs` files.
pub fn count_extension_host_ideapp_tree(ext_host_src_dir: &Path) -> Result<usize, String> {
    if !ext_host_src_dir.is_dir() {
        return Err(format!(
            "Directory `{}` not found. The path has changed or the crate was moved. If the crate was moved, update the ratchet target path in this PR.",
            ext_host_src_dir.display().to_string().replace('\\', "/")
        ));
    }

    let (total, rs_files) = count_ideapp_refs_in_dir(ext_host_src_dir).map_err(|e| {
        format!(
            "Failed to read directory `{}`: {e}",
            ext_host_src_dir.display().to_string().replace('\\', "/")
        )
    })?;

    if rs_files == 0 {
        return Err(format!(
            "Directory `{}` contains no `.rs` files. The path has changed or source files were moved.",
            ext_host_src_dir.display().to_string().replace('\\', "/")
        ));
    }

    Ok(total)
}

/// Checks the `IdeApp` reference ratchet for `mcp_host.rs` (+ subfolder) and the extension-host crate.
///
/// Both targets must exist and have counts matching their declared constants:
/// - If path is missing or empty: rejected with `PathMissing` (never counted as 0).
/// - If actual > max_allowed: rejected with `Exceeded` (coupling increased).
/// - If actual < max_allowed: rejected with `Shrank` (ratchet must be lowered in the same PR).
pub fn check_mcp_host_ideapp_ratchet(
    shell_src_dir: &Path,
    extension_host_src_dir: &Path,
    max_mcp: usize,
    max_ext: usize,
) -> Vec<IdeAppRatchetMismatch> {
    let mut mismatches = Vec::new();

    let mcp_label = "crawrad-ide/src/ide_app/mcp_host.rs (and ide_app/mcp_host/**)".to_string();
    match count_mcp_ideapp_tree(shell_src_dir) {
        Ok(mcp_actual) => {
            if mcp_actual > max_mcp {
                mismatches.push(IdeAppRatchetMismatch::Exceeded {
                    file: mcp_label,
                    actual: mcp_actual,
                    max_allowed: max_mcp,
                });
            } else if mcp_actual < max_mcp {
                mismatches.push(IdeAppRatchetMismatch::Shrank {
                    file: mcp_label,
                    actual: mcp_actual,
                    max_allowed: max_mcp,
                });
            }
        }
        Err(reason) => {
            mismatches.push(IdeAppRatchetMismatch::PathMissing {
                path: mcp_label,
                reason,
            });
        }
    }

    let ext_label = "crawrad-extension-host/src/".to_string();
    match count_extension_host_ideapp_tree(extension_host_src_dir) {
        Ok(ext_actual) => {
            if ext_actual > max_ext {
                mismatches.push(IdeAppRatchetMismatch::Exceeded {
                    file: ext_label,
                    actual: ext_actual,
                    max_allowed: max_ext,
                });
            } else if ext_actual < max_ext {
                mismatches.push(IdeAppRatchetMismatch::Shrank {
                    file: ext_label,
                    actual: ext_actual,
                    max_allowed: max_ext,
                });
            }
        }
        Err(reason) => {
            mismatches.push(IdeAppRatchetMismatch::PathMissing {
                path: ext_label,
                reason,
            });
        }
    }

    mismatches
}

/// Extracts real package dependencies from a Cargo.toml text using full TOML parsing.
///
/// Handles normal dependencies, renamed dependencies (`alias = { package = "real-name", ... }`),
/// target-specific dependencies, dev-dependencies (if requested), and build-dependencies.
pub fn extract_effective_dependencies(
    cargo_toml_content: &str,
    include_dev: bool,
) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let Ok(root_table) = toml::from_str::<toml::Table>(cargo_toml_content) else {
        return deps;
    };

    let sections = if include_dev {
        vec!["dependencies", "dev-dependencies", "build-dependencies"]
    } else {
        vec!["dependencies", "build-dependencies"]
    };

    for section in &sections {
        if let Some(tbl) = root_table.get(*section).and_then(|v| v.as_table()) {
            extract_deps_from_table(tbl, &mut deps);
        }
    }

    if let Some(target_tbl) = root_table.get("target").and_then(|v| v.as_table()) {
        for (_target_name, target_val) in target_tbl {
            if let Some(tbl) = target_val.as_table() {
                for section in &sections {
                    if let Some(dep_tbl) = tbl.get(*section).and_then(|v| v.as_table()) {
                        extract_deps_from_table(dep_tbl, &mut deps);
                    }
                }
            }
        }
    }

    deps
}

fn extract_deps_from_table(
    table: &toml::map::Map<String, toml::Value>,
    out: &mut BTreeSet<String>,
) {
    for (key, val) in table {
        if let Some(dep_table) = val.as_table()
            && let Some(pkg_name) = dep_table.get("package").and_then(|p| p.as_str())
        {
            out.insert(pkg_name.to_string());
            continue;
        }
        out.insert(key.clone());
    }
}

/// Checks that non-visual crates never depend on `makepad-widgets`, neither directly nor transitively.
///
/// Looks at production dependencies (dependencies, build-dependencies, target-dependencies).
pub fn check_makepad_dependencies(crates_dir: &Path) -> Vec<MakepadDependencyViolation> {
    let mut violations = Vec::new();
    let Ok(entries) = std::fs::read_dir(crates_dir) else {
        return violations;
    };

    let allowed: BTreeSet<&str> = ALLOWED_MAKEPAD_CRATES.iter().copied().collect();
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut manifest_paths: BTreeMap<String, PathBuf> = BTreeMap::new();

    // 1. Read all crate manifests and extract real production dependency names
    for entry in entries.flatten() {
        let crate_path = entry.path();
        if !crate_path.is_dir() {
            continue;
        }
        let crate_name = crate_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();

        let manifest = crate_path.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }

        let Ok(content) = std::fs::read_to_string(&manifest) else {
            continue;
        };

        let deps = extract_effective_dependencies(&content, false);
        graph.insert(crate_name.clone(), deps);
        manifest_paths.insert(crate_name, manifest);
    }

    // 2. Check each non-allowed crate for direct or transitive reachability to makepad-widgets
    for (crate_name, deps) in &graph {
        if allowed.contains(crate_name.as_str()) {
            continue;
        }

        // Direct check
        if deps.contains("makepad-widgets") {
            violations.push(MakepadDependencyViolation {
                crate_name: crate_name.clone(),
                path_or_manifest: manifest_paths
                    .get(crate_name)
                    .map(|p| short_path(p, crates_dir))
                    .unwrap_or_default(),
                is_transitive: false,
            });
            continue;
        }

        // Transitive check via BFS within the workspace
        if let Some(path) = find_makepad_path(crate_name, &graph) {
            violations.push(MakepadDependencyViolation {
                crate_name: crate_name.clone(),
                path_or_manifest: path.join(" -> "),
                is_transitive: true,
            });
        }
    }

    violations.sort();
    violations
}

/// Finds a directed dependency chain from `start_crate` to `makepad-widgets` through workspace crates.
fn find_makepad_path(
    start_crate: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
) -> Option<Vec<String>> {
    let mut queue: VecDeque<(String, Vec<String>)> = VecDeque::new();
    let mut visited: BTreeSet<String> = BTreeSet::new();

    queue.push_back((start_crate.to_string(), vec![start_crate.to_string()]));
    visited.insert(start_crate.to_string());

    while let Some((current, path)) = queue.pop_front() {
        if let Some(neighbors) = graph.get(&current) {
            if neighbors.contains("makepad-widgets") {
                let mut full_path = path;
                full_path.push("makepad-widgets".to_string());
                return Some(full_path);
            }

            for neighbor in neighbors {
                if graph.contains_key(neighbor) && !visited.contains(neighbor) {
                    visited.insert(neighbor.clone());
                    let mut next_path = path.clone();
                    next_path.push(neighbor.clone());
                    queue.push_back((neighbor.clone(), next_path));
                }
            }
        }
    }

    None
}

/// Checks that no crate in the workspace declares a dependency on `crawrad-ide`.
pub fn check_shell_dependencies(crates_dir: &Path) -> Vec<ShellDependencyViolation> {
    let mut violations = Vec::new();
    let Ok(entries) = std::fs::read_dir(crates_dir) else {
        return violations;
    };

    for entry in entries.flatten() {
        let crate_path = entry.path();
        if !crate_path.is_dir() {
            continue;
        }
        let crate_name = crate_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();

        if crate_name == "crawrad-ide" {
            continue;
        }

        let manifest = crate_path.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }

        let Ok(content) = std::fs::read_to_string(&manifest) else {
            continue;
        };

        let deps = extract_effective_dependencies(&content, true);
        if deps.contains("crawrad-ide") {
            violations.push(ShellDependencyViolation {
                crate_name,
                cargo_toml_path: short_path(&manifest, crates_dir),
            });
        }
    }

    violations.sort();
    violations
}

/// Checks that files in the root of `crates/crawrad-ide/src/` exactly match `ALLOWED_SHELL_ROOT_FILES`.
///
/// Both unexpected new files AND missing files that were removed without updating the list are rejected.
pub fn check_shell_root_files(shell_src_dir: &Path) -> Result<(), ShellRootMismatch> {
    let mut actual_files = BTreeSet::new();
    if let Ok(entries) = std::fs::read_dir(shell_src_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && p.extension().is_some_and(|ext| ext == "rs")
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
            {
                actual_files.insert(name.to_string());
            }
        }
    }

    let allowed: BTreeSet<String> = ALLOWED_SHELL_ROOT_FILES
        .iter()
        .map(|s| s.to_string())
        .collect();

    let unexpected: Vec<String> = actual_files.difference(&allowed).cloned().collect();
    let missing: Vec<String> = allowed.difference(&actual_files).cloned().collect();

    if unexpected.is_empty() && missing.is_empty() {
        Ok(())
    } else {
        Err(ShellRootMismatch {
            unexpected_files: unexpected,
            missing_files: missing,
        })
    }
}

/// Counts total source lines in `crates/crawrad-ide/src/` outside any `test/` directory.
pub fn count_shell_source_lines(shell_src_dir: &Path) -> usize {
    let mut total = 0;
    count_lines_recursive(shell_src_dir, &mut total);
    total
}

/// Evaluates whether the shell line count strictly respects the ratchet.
///
/// If actual > max_allowed: rejected (code was added).
/// If actual < max_allowed: rejected (code was removed, ratchet must be lowered in the same PR).
pub fn check_shell_line_ratchet(
    shell_src_dir: &Path,
    max_allowed: usize,
) -> Result<usize, LineRatchetMismatch> {
    let actual_lines = count_shell_source_lines(shell_src_dir);
    if actual_lines > max_allowed {
        Err(LineRatchetMismatch::Exceeded {
            actual: actual_lines,
            max_allowed,
        })
    } else if actual_lines < max_allowed {
        Err(LineRatchetMismatch::Shrank {
            actual: actual_lines,
            max_allowed,
        })
    } else {
        Ok(actual_lines)
    }
}

/// Recursively traverses directory counting lines of `.rs` files, skipping any path component named `test`.
fn count_lines_recursive(dir: &Path, total: &mut usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let is_test_dir = p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name == "test");
            if !is_test_dir {
                count_lines_recursive(&p, total);
            }
        } else if p.is_file()
            && p.extension().is_some_and(|ext| ext == "rs")
            && let Ok(content) = std::fs::read_to_string(&p)
        {
            *total += content.lines().count();
        }
    }
}

/// Evaluates whether all individual `.rs` files in `crates/crawrad-ide/src/` (outside `test/`)
/// stay under `MAX_SHELL_FILE_LINES` (1,500 lines) or strictly equal their grandfathered exceptions.
pub fn check_shell_file_lines(
    shell_src_dir: &Path,
    max_file_lines: usize,
    exceptions: &[(&str, usize)],
) -> Vec<ShellFileLineMismatch> {
    let mut mismatches = Vec::new();
    let mut files = Vec::new();
    collect_shell_files(shell_src_dir, &mut files);

    let mut matched_exceptions = HashSet::new();

    for (rel_path, actual_lines) in &files {
        let matching_exc = exceptions.iter().find(|(path, _)| {
            let p = path.replace('\\', "/");
            rel_path == &p || rel_path.ends_with(&format!("/{p}"))
        });

        if let Some((exc_path, expected_lines)) = matching_exc {
            matched_exceptions.insert(*exc_path);
            if *actual_lines > *expected_lines {
                mismatches.push(ShellFileLineMismatch::ExceptionExceeded {
                    file: rel_path.clone(),
                    actual: *actual_lines,
                    expected: *expected_lines,
                });
            } else if *actual_lines < *expected_lines {
                mismatches.push(ShellFileLineMismatch::ExceptionShrank {
                    file: rel_path.clone(),
                    actual: *actual_lines,
                    expected: *expected_lines,
                });
            }
        } else if *actual_lines > max_file_lines {
            mismatches.push(ShellFileLineMismatch::UnregisteredFileExceeded {
                file: rel_path.clone(),
                actual: *actual_lines,
                max_allowed: max_file_lines,
            });
        }
    }

    // Check for entries in exceptions that were never found on disk
    for (exc_path, _) in exceptions {
        if !matched_exceptions.contains(exc_path) {
            mismatches.push(ShellFileLineMismatch::MissingFile {
                file: exc_path.to_string(),
            });
        }
    }

    mismatches
}

fn collect_shell_files(dir: &Path, out: &mut Vec<(String, usize)>) {
    collect_shell_files_recursive(dir, dir, out);
}

fn collect_shell_files_recursive(dir: &Path, root: &Path, out: &mut Vec<(String, usize)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let is_test_dir = p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name == "test");
            if !is_test_dir {
                collect_shell_files_recursive(&p, root, out);
            }
        } else if p.is_file()
            && p.extension().is_some_and(|ext| ext == "rs")
            && let Ok(content) = std::fs::read_to_string(&p)
        {
            let count = content.lines().count();
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, count));
        }
    }
}

/// The path from `crates/`, with forward slashes so diagnostics read identically across platforms.
fn short_path(file: &Path, crates_dir: &Path) -> String {
    file.strip_prefix(crates_dir)
        .unwrap_or(file)
        .display()
        .to_string()
        .replace('\\', "/")
}

#[cfg(test)]
#[path = "test/architecture_gate/test.rs"]
mod tests;
