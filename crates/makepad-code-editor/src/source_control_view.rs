//! The Source Control panel: the branch, the message box, and the three
//! lists of changed files (#153).
//!
//! The view paints what `crawrad_host::source_control` decided and reports
//! what was pressed. It holds no opinion about git: which list a file is in,
//! which button a row offers and whether Commit may be pressed all arrive
//! already answered.

use makepad_widgets::*;

use crate::history_lanes::HistoryLanesWidgetExt;

/// One drawn line.
///
/// `(heading, text, note, letter, folded, selected, staged, discard offered)`
/// — a heading carries its title in `text` and its count in `note`; a file
/// carries its name in `text` and the folders above it in `note`.
///
/// `staged` turns the main button's plus into a minus, and the last field is
/// what shows the discard button at all. Both are decided by the model
/// (`crawrad_host::source_control::view_rows`), so a row cannot offer a
/// gesture the model would refuse.
pub type ScRowParts = (bool, String, String, String, bool, bool, bool, bool);

/// One row of the commit menu: `(label, what it warns, enabled)`.
pub type ScWayParts = (String, String, bool);

/// One row of the branch menu: `(name, this is the one we are on)`.
pub type ScBranchParts = (String, bool);

/// One row of the history: `(short hash, subject, who wrote it and when)`.
///
/// The hash is drawn in the code font and the rest in the panel's: a hash is
/// a token to be copied character by character, and a proportional font makes
/// `1`, `l` and `I` the same shape.
/// One commit: short hash, subject, who and when, and the graph's lanes
/// beside it -- the commit's own line, then the line under it.
pub type ScHistoryParts = (String, String, String, crate::history_lanes::ScLanes);

/// One row of the remote menu: `(label, why it cannot run)`.
///
/// The second is empty when it can. A row that cannot run is still drawn,
/// with its sentence under it: an item that disappears teaches the person
/// that the panel is missing features.
pub type ScShareParts = (String, String);

/// The head: `(branch, tracking, why Commit is blocked, Commit enabled, the
/// one sentence that replaces the list, the Discard question)`.
///
/// The blocked sentence is shown whether or not the button is enabled,
/// because a grey button with nothing beside it is the defect this panel
/// exists to avoid repeating. The question is empty while nothing waits.
pub type ScHeadParts = (String, String, String, bool, String, String);

/// What the Source Control view was asked this frame.
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum SourceControlAction {
    None,
    /// Ask git again.
    Refresh,
    /// No repository here: clone one (#350).
    Clone,
    /// The commit message changed.
    Message(String),
    /// Commit what is staged, the plain way.
    Commit,
    /// Open or close the menu of ways to commit.
    WaysMenu,
    /// One of the ways in that menu was picked, by its index in
    /// `crawrad_host::source_control::CommitWay::ALL`.
    CommitWay(usize),
    /// Open or close the menu of branches.
    BranchMenu,
    /// What the person typed in the branch box: it filters the menu, and it
    /// is also the name a new branch would get.
    FindBranch(String),
    /// A branch in that menu was picked, by its index in the rows the menu
    /// DREW -- which is the filtered list, not every branch.
    SwitchTo(usize),
    /// Start a branch with the name in the box, and move to it.
    StartBranch,
    /// Open or close the menu of ways to reach the remote.
    SharesMenu,
    /// Open or close the branch's history.
    HistoryMenu,
    /// One of those ways was picked, by its index in
    /// `crawrad_host::source_control::ShareWay::ALL`.
    Share(usize),
    /// A heading was clicked: fold it or open it.
    Fold(usize),
    /// A file row was clicked: open the file.
    Open(usize),
    /// The row's or heading's main button: stage, or unstage.
    Primary(usize),
    /// The row's or heading's discard button: it only ASKS.
    Discard(usize),
    /// The question answered yes.
    DiscardNow,
    /// The question answered no.
    Keep,
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::history_lanes::*;

    ScText = <Label> {
        width: Fit, height: Fit,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #e7e7ea }
        text: ""
    }
    ScMuted = <ScText> { draw_text: { color: #98989b } }
    ScCode = <ScText> { draw_text: { text_style: <THEME_FONT_CODE> { font_size: 9.0 } } }

    // The letter git writes for the change, in its own badge. Drawn, so the
    // colour says the same thing as the letter for anyone who reads colour
    // faster than text.
    ScLetter = <RoundedView> {
        width: 16.0, height: 16.0,
        align: { x: 0.5, y: 0.5 },
        // A 16 px pill takes 4, not 8: Makepad draws twice the border_radius.
        draw_bg: { border_radius: 4.0, color: #00000000 }
        mark = <ScCode> { draw_text: { text_style: { font_size: 8.5 } } text: "" }
    }

    // The count of a list, as a pill on its heading.
    ScCount = <RoundedView> {
        width: Fit, height: 15.0,
        align: { x: 0.5, y: 0.5 },
        padding: { left: 6.0, right: 6.0 },
        draw_bg: { border_radius: 3.75, color: #3a3a3d }
        many = <ScText> { draw_text: { text_style: { font_size: 8.0 } color: #d7d7da } text: "" }
    }

    ScChevron = <View> {
        width: 10.0, height: 10.0,
        show_bg: true,
        draw_bg: {
            instance open: 1.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                if self.open > 0.5 {
                    sdf.move_to(c.x - 3.0, c.y - 1.5);
                    sdf.line_to(c.x, c.y + 1.5);
                    sdf.line_to(c.x + 3.0, c.y - 1.5);
                } else {
                    sdf.move_to(c.x - 1.5, c.y - 3.0);
                    sdf.line_to(c.x + 1.5, c.y);
                    sdf.line_to(c.x - 1.5, c.y + 3.0);
                }
                sdf.stroke(#98989b, 1.2);
                return sdf.result;
            }
        }
    }

    // `+` to stage and `-` to unstage: one button, one instance, so a row
    // cannot show the wrong one while the model says otherwise.
    ScPrimary = <Button> {
        width: 20.0, height: 20.0, text: "", margin: 0.0, padding: 0.0
        draw_bg: {
            instance minus: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                let ink = mix(#b7b7ba, #ffffff, self.hover);
                sdf.move_to(c.x - 4.0, c.y);
                sdf.line_to(c.x + 4.0, c.y);
                sdf.stroke(ink, 1.4);
                if self.minus < 0.5 {
                    sdf.move_to(c.x, c.y - 4.0);
                    sdf.line_to(c.x, c.y + 4.0);
                    sdf.stroke(ink, 1.4);
                }
                return sdf.result;
            }
        }
    }

    // The discard arrow: an open ring turning back on itself.
    ScDiscard = <Button> {
        width: 20.0, height: 20.0, text: "", margin: 0.0, padding: 0.0
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                let ink = mix(#b7b7ba, #e2726b, self.hover);
                sdf.arc_round_caps(c.x, c.y, 5.0, 2.0, 7.0, 1.3);
                sdf.fill(ink);
                sdf.move_to(c.x - 5.0, c.y - 4.0);
                sdf.line_to(c.x - 5.0, c.y - 0.5);
                sdf.line_to(c.x - 1.5, c.y - 0.5);
                sdf.stroke(ink, 1.3);
                return sdf.result;
            }
        }
    }

    ScRefresh = <Button> {
        width: 22.0, height: 22.0, text: ""
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                let ink = mix(#b7b7ba, #ffffff, self.hover);
                sdf.arc_round_caps(c.x, c.y, 5.5, 0.6, 5.6, 1.4);
                sdf.fill(ink);
                sdf.move_to(c.x + 5.5, c.y - 4.5);
                sdf.line_to(c.x + 5.5, c.y - 0.5);
                sdf.line_to(c.x + 1.5, c.y - 0.5);
                sdf.stroke(ink, 1.4);
                return sdf.result;
            }
        }
    }

    // One row of the commit menu: what it does, and under it the warning
    // when it has one.
    // A View and not a Button: a Button brings a height of its own, and four
    // of them turned a four-line menu into a column of gaps.
    ScWay = <View> {
        width: Fill, height: Fit,
        flow: Down,
        cursor: Hand,
        show_bg: true,
        draw_bg: { color: #00000000 }
        padding: { left: 10.0, right: 10.0, top: 5.0, bottom: 5.0 },
        label = <ScText> { draw_text: { text_style: { font_size: 8.5 } } }
        // No `visible` here: a Label has no such field in this Makepad -- the
        // DSL gate says `no matching field: visible` -- which is why a row
        // with no warning gets a height of zero instead.
        warning = <ScMuted> {
            width: Fill, height: 0.0,
            margin: { top: 2.0 },
            draw_text: { wrap: Word, text_style: { font_size: 8.0 } color: #e0a08a }
        }
    }

    // One row of the branch menu: the name, and a mark on the one we are on.
    // A View and not a Button, for the reason `ScWay` is one.
    ScBranch = <View> {
        width: Fill, height: 22.0,
        flow: Right, align: { y: 0.5 },
        cursor: Hand,
        show_bg: true,
        draw_bg: { color: #00000000 }
        padding: { left: 10.0, right: 10.0 },
        spacing: 6.0,
        label = <ScText> { draw_text: { text_style: { font_size: 8.5 } } }
        spacer = <View> { width: Fill, height: 1.0 }
        here = <ScMuted> { draw_text: { text_style: { font_size: 8.0 } color: #de5a2b } }
    }

    // A CLOCK, drawn. The icon is ink in a shader and not a glyph from a
    // font, for the reason the whole chrome is: a font is a licence and a
    // dependency, and a character picked out of one is not a set.
    ScHistory = <Button> {
        width: 22.0, height: 22.0, text: ""
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                let ink = mix(#b7b7ba, #ffffff, self.hover);
                // The face: a ring, so the hands are read against the panel
                // and not against a filled disc.
                sdf.circle(c.x, c.y, 6.5);
                sdf.stroke(ink, 1.4);
                // Ten past ten, which is where a clock in an icon always
                // points: the two hands are furthest apart there, so neither
                // disappears into the other at this size.
                sdf.move_to(c.x, c.y);
                sdf.line_to(c.x, c.y - 3.6);
                sdf.stroke(ink, 1.4);
                sdf.move_to(c.x, c.y);
                sdf.line_to(c.x + 2.8, c.y + 1.2);
                sdf.stroke(ink, 1.4);
                return sdf.result;
            }
        }
    }

    // One commit of the history. A View and not a Button, for the reason
    // `ScWay` is one: a Button brings a height of its own, and twelve of
    // them turn a list into a column of gaps.
    ScCommit = <HistoryLanes> {
        width: Fill, height: Fit,
        flow: Down,
        show_bg: true,
        draw_bg: { color: #00000000 }
        padding: { left: 10.0, right: 10.0, top: 4.0, bottom: 4.0 },
        top = <View> {
            width: Fill, height: Fit,
            flow: Right, align: { y: 0.5 },
            spacing: 6.0,
            // The hash in the CODE font, where `1`, `l` and `I` are three
            // shapes: it is a token a person copies character by character.
            hash = <ScCode> {
                draw_text: { text_style: { font_size: 8.5 } color: #de5a2b }
            }
            // `Fit` and `clip_x` above it: asked to Fill, this Makepad WRAPS
            // the text, and a subject of two lines climbs over the row above.
            subject = <ScText> { draw_text: { text_style: { font_size: 8.5 } } }
        }
        who = <ScMuted> {
            width: Fill, height: Fit,
            draw_text: { text_style: { font_size: 8.0 } }
        }
    }

    ScRow = <View> {
        width: Fill, height: 22.0,
        flow: Overlay,
        show_bg: true,
        draw_bg: { color: #00000000 }
        btn = <Button> {
            width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: ""
            draw_bg: { border_size: 0.0, color: #00000000, color_hover: #262a31, color_down: #262a31 }
        }
        face = <View> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            // The right edge stops BEFORE the scroll bar. A `PortalList`
            // draws its bar OVER the rows, so a row that runs to the panel's
            // edge puts its two buttons under the bar: they sit crooked, and
            // the bar lands on top of them. The bar is 10 wide in this
            // theme; 8 of breathing room beside it is the same gap every
            // other row in the panel keeps.
            padding: { left: 12.0, right: 18.0 },
            spacing: 0.0,
            // **Two columns, and the right one is fixed.** The owner's rule,
            // 09/12/2026: one column for the text, one for the marks, and
            // the marks always in the same place.
            //
            // Before this the row was one line of boxes, so the buttons sat
            // wherever the name and the folder happened to end: a different
            // `x` on every row, and on a long one the `+` pushed past the
            // edge and vanished. Budgets were tried first -- how many
            // characters a name may take, how many the folder -- and a
            // budget cannot hold a layout: it only decides how often it
            // breaks.
            //
            // The text column takes what is left and CUTS what does not fit.
            // The whole path is in the row's `path`, which is what the MCP
            // read gives, and the panel widens when somebody wants more.
            words = <View> {
                width: Fill, height: Fill,
                flow: Right, align: { y: 0.5 },
                spacing: 6.0,
                clip_x: true,
                chevron = <ScChevron> {}
                // The letter sits on the LEFT, and it is not a matter of
                // taste: on the right a deep folder pushed it off the row
                // and it vanished, and a mark that is sometimes invisible is
                // worse than one in a place that never moves.
                letter = <ScLetter> {}
                // `Fit`, both of them: asked to Fill, this Makepad WRAPS the
                // text instead of cutting it, and the second line climbs
                // over the row above. Fit never wraps, and the column's
                // `clip_x` is what cuts.
                name = <ScCode> {}
                note = <ScMuted> {
                    width: Fit, height: Fit,
                    draw_text: { text_style: { font_size: 8.0 } }
                }
            }
            // The marks' own column, pushed right by the Fill beside it and
            // exactly as wide as what it holds.
            //
            // `Fit` and not a number: a number has to be guessed for the
            // widest case, and the guess was wrong on the first try -- a
            // heading carries a COUNT beside the two buttons, so 74 fitted
            // the file rows and cut the heading's `+` in half. With `Fit`
            // the column asks for what it needs, the count grows leftwards,
            // and the two buttons end at the same `x` on every row, which
            // is the whole point.
            marks = <View> {
                width: Fit, height: Fill,
                flow: Right, align: { x: 1.0, y: 0.5 },
                spacing: 6.0,
                count = <ScCount> {}
                discard = <ScDiscard> {}
                primary = <ScPrimary> {}
            }
        }
    }

    pub SourceControlView = {{SourceControlView}} {
        width: Fill, height: Fill,
        flow: Down,
        header = <View> {
            width: Fill, height: Fit,
            flow: Right, align: { y: 0.5 }, spacing: 8.0,
            padding: { left: 12.0, right: 12.0, top: 10.0, bottom: 8.0 },
            // The branch NAME is the button that opens the menu: it is what
            // the person looks at to know where they are, so it is where
            // they reach to go somewhere else.
            branch_open = <Button> {
                width: Fit, height: 22.0, margin: 0.0,
                padding: { left: 6.0, right: 6.0 },
                text: ""
                draw_text: {
                    text_style: <THEME_FONT_BOLD> { font_size: 9.5 }
                    color: #e7e7ea, color_hover: #ffffff, color_down: #ffffff
                }
                draw_bg: {
                    border_radius: 3.0, border_size: 0.0,
                    color: #00000000, color_hover: #262a31, color_down: #262a31
                }
            }
            // How far the branch is from its upstream IS the control that
            // reaches the remote: it is the thing a person looks at to know
            // whether they are behind, so it is where they reach to fix it.
            // A Button and not a Label, and its text can be empty -- level
            // with the upstream there is nothing to report, and the row
            // keeps a word (`Remote`) so the way out never disappears.
            shares_open = <Button> {
                width: Fit, height: 20.0, margin: 0.0,
                padding: { left: 6.0, right: 6.0 },
                text: ""
                draw_text: {
                    text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                    color: #b7b7ba, color_hover: #ffffff, color_down: #ffffff
                }
                draw_bg: {
                    border_radius: 3.0, border_size: 0.0,
                    color: #00000000, color_hover: #262a31, color_down: #262a31
                }
            }
            spacer = <View> { width: Fill, height: 1.0 }
            history_open = <ScHistory> {}
            refresh = <ScRefresh> {}
        }
        // The menu of ways to reach the remote, under the indicator that
        // opens it. `ScWay` again, and not a template of its own: these rows
        // are the same shape as the commit menu's -- a label, and the
        // sentence that refuses it under the label.
        shares = <RoundedView> {
            width: Fill, height: Fit,
            flow: Down,
            visible: false,
            margin: { left: 12.0, right: 12.0, bottom: 6.0 },
            draw_bg: { border_radius: 4.0, border_size: 1.0, color: #26292b, border_color: #4d4f52 }
            share_0 = <ScWay> {}
            share_1 = <ScWay> {}
            share_2 = <ScWay> {}
        }
        // The menu of branches, under the name that opens it. The box above
        // the rows does both jobs the reference gives it: it filters what is
        // there, and it names what is not there yet.
        branches = <RoundedView> {
            width: Fill, height: Fit,
            flow: Down,
            visible: false,
            margin: { left: 12.0, right: 12.0, bottom: 6.0 },
            padding: { top: 4.0, bottom: 4.0 },
            draw_bg: { border_radius: 4.0, border_size: 1.0, color: #26292b, border_color: #4d4f52 }
            // One control again, by the same rule and built the same way:
            // one skin, and the field and the button sitting inside it. The
            // button has a FIXED width because it paints itself, and a
            // `fn pixel` of its own on a widget that is not fixed-width
            // shrinks that widget's quad -- measured here twice.
            find_row = <View> {
                width: Fill, height: Fit,
                flow: Overlay,
                margin: { left: 4.0, right: 4.0, bottom: 4.0 },
                skin = <RoundedView> {
                    width: Fill, height: 24.0,
                    draw_bg: {
                        border_radius: 4.0, border_size: 1.0,
                        color: #1f2123, border_color: #3a3d40
                    }
                }
                face = <View> {
                    width: Fill, height: 24.0,
                    flow: Right, spacing: 0.0,
                    // Invisible: the shape under it is the skin's. Every
                    // colour the box has, and its border, or one of its
                    // states draws a second rounded box inside this one.
                    find = <TextInput> {
                        width: Fill, height: Fill,
                        empty_text: "Find a branch, or name one"
                        draw_bg: {
                            border_size: 0.0,
                            color: #00000000, color_hover: #00000000,
                            color_focus: #00000000, color_down: #00000000,
                            color_empty: #00000000, color_disabled: #00000000
                        }
                    }
                    start = <View> {
                        width: 58.0, height: Fill,
                        align: { x: 0.5, y: 0.5 },
                        cursor: Hand,
                        show_bg: true,
                        draw_bg: {
                            fn pixel(self) -> vec4 {
                                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                                // Rounded on all four corners, but drawn
                                // starting OUTSIDE the quad on the left, so
                                // the two left corners are clipped away and
                                // that edge comes out straight against the
                                // field. `box_all` cannot do this: with a
                                // radius of zero its distance never goes
                                // negative on that side, so that side does
                                // not fill at all -- measured, twice, on the
                                // running IDE.
                                sdf.box(
                                    -8.0, 1.0,
                                    self.rect_size.x + 7.0, self.rect_size.y - 2.0,
                                    3.0
                                );
                                sdf.fill(#de5a2b);
                                return sdf.result;
                            }
                        }
                        label = <ScText> {
                            text: "Create"
                            draw_text: {
                                text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                                color: #ffffff
                            }
                        }
                    }
                }
            }
            branch_0 = <ScBranch> {}
            branch_1 = <ScBranch> {}
            branch_2 = <ScBranch> {}
            branch_3 = <ScBranch> {}
            branch_4 = <ScBranch> {}
            branch_5 = <ScBranch> {}
            branch_6 = <ScBranch> {}
            branch_7 = <ScBranch> {}
            branch_8 = <ScBranch> {}
            branch_9 = <ScBranch> {}
            branch_10 = <ScBranch> {}
            branch_11 = <ScBranch> {}
            // What the rows had no room for. A menu that stops without
            // saying so looks like a repository with that many branches.
            left_over = <ScMuted> {
                width: Fill, height: 0.0,
                margin: { left: 10.0 },
                draw_text: { text_style: { font_size: 8.0 } }
            }
        }
        // The branch's history, under the header that opens it. The same box
        // the other three menus are, because it is the same thing: a list
        // that appears over the panel and goes away again.
        history = <RoundedView> {
            width: Fill, height: Fit,
            flow: Down,
            visible: false,
            clip_x: true,
            margin: { left: 12.0, right: 12.0, bottom: 6.0 },
            padding: { top: 4.0, bottom: 4.0 },
            draw_bg: { border_radius: 4.0, border_size: 1.0, color: #26292b, border_color: #4d4f52 }
            commit_0 = <ScCommit> {}
            commit_1 = <ScCommit> {}
            commit_2 = <ScCommit> {}
            commit_3 = <ScCommit> {}
            commit_4 = <ScCommit> {}
            commit_5 = <ScCommit> {}
            commit_6 = <ScCommit> {}
            commit_7 = <ScCommit> {}
            commit_8 = <ScCommit> {}
            commit_9 = <ScCommit> {}
            commit_10 = <ScCommit> {}
            commit_11 = <ScCommit> {}
            // What the rows had no room for, or the one sentence that
            // replaces them: a repository before its first commit is not an
            // empty box, it is something true to say.
            left_over = <ScMuted> {
                width: Fill, height: 0.0,
                margin: { left: 10.0 },
                draw_text: { text_style: { font_size: 8.0 } }
            }
        }
        message = <TextInput> {
            width: Fill, height: 26.0,
            margin: { left: 12.0, right: 12.0, bottom: 6.0 },
            empty_text: "Message"
        }
        commit_bar = <View> {
            width: Fill, height: Fit,
            flow: Down, spacing: 5.0,
            padding: { left: 12.0, right: 12.0, bottom: 8.0 },
            // One button and a chevron beside it, the shape of the
            // reference: the button does the plain thing, the chevron opens
            // the ways of doing it.
            // ONE control, not two. A button with another glued in front
            // of it is a single component: one shape, drawn once, with the
            // halves living INSIDE it. Two pills side by side read as two
            // separate things -- the owner's rule, 09/12/2026.
            //
            // The shape is the skin, and the halves are hit areas on top of
            // it. The other way round -- two buttons, each rounding only its
            // outer corners -- cannot be built here: a `fn pixel` of its own
            // on a `width: Fill` Button shrinks that button's quad to a
            // fraction of its walk, measured on the running IDE, so the left
            // half stopped a third of the way across the row.
            commit_row = <View> {
                width: Fill, height: Fit,
                flow: Overlay,
                skin = <RoundedView> {
                    width: Fill, height: 26.0,
                    draw_bg: { border_radius: 4.0, border_size: 0.0, color: #de5a2b }
                }
                halves = <View> {
                    width: Fill, height: 26.0,
                    flow: Right, spacing: 0.0,
                    commit = <View> {
                        width: Fill, height: Fill,
                        align: { x: 0.5, y: 0.5 },
                        cursor: Hand,
                        label = <ScText> {
                            text: "Commit"
                            draw_text: {
                                text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                                color: #ffffff
                            }
                        }
                    }
                    ways_open = <View> {
                        width: 24.0, height: Fill,
                        cursor: Hand,
                        show_bg: true,
                        // Only the chevron: the colour under it belongs to
                        // the skin, so nothing here may paint a background.
                        draw_bg: {
                            fn pixel(self) -> vec4 {
                                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                                let c = self.rect_size * 0.5;
                                sdf.move_to(c.x - 3.5, c.y - 1.5);
                                sdf.line_to(c.x, c.y + 2.0);
                                sdf.line_to(c.x + 3.5, c.y - 1.5);
                                sdf.stroke(#ffffff, 1.4);
                                return sdf.result;
                            }
                        }
                    }
                }
            }
            why = <ScMuted> {
                width: Fill, height: Fit,
                draw_text: { wrap: Word, text_style: { font_size: 8.5 } color: #8d8d90 }
            }
            // The menu of ways, under the button that opens it.
            ways = <RoundedView> {
                width: Fill, height: Fit,
                flow: Down,
                visible: false,
                draw_bg: { border_radius: 4.0, border_size: 1.0, color: #26292b, border_color: #4d4f52 }
                way_0 = <ScWay> {}
                way_1 = <ScWay> {}
                way_2 = <ScWay> {}
                way_3 = <ScWay> {}
            }
        }
        // The question a Discard asks. It is a bar and not a dialog because
        // the answer belongs beside the list it is about -- and because this
        // panel must never throw work away on one click.
        question_bar = <RoundedView> {
            width: Fill, height: Fit,
            flow: Down, spacing: 6.0,
            margin: { left: 12.0, right: 12.0, bottom: 8.0 },
            padding: 8.0,
            visible: false,
            draw_bg: { border_radius: 4.0, border_size: 1.0, color: #3a2224, border_color: #6b3530 }
            question = <ScText> {
                width: Fill, height: Fit,
                draw_text: { text_style: { font_size: 8.5 } color: #f2a3a0 }
            }
            answers = <View> {
                width: Fill, height: Fit,
                flow: Right, spacing: 8.0,
                discard_now = <Button> {
                    width: Fit, height: 22.0,
                    padding: { left: 10.0, right: 10.0 },
                    text: "Discard"
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #ffffff }
                    draw_bg: {
                        border_radius: 4.0, border_size: 1.0,
                        color: #8f3a35, color_hover: #a4433d, color_down: #7c312d,
                        border_color_1: #8f3a35, border_color_2: #8f3a35
                    }
                }
                keep = <Button> {
                    width: Fit, height: 22.0,
                    padding: { left: 10.0, right: 10.0 },
                    text: "Keep"
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #e7e7ea }
                    draw_bg: {
                        border_radius: 4.0, border_size: 1.0,
                        color: #2b2b2d, color_hover: #343437, color_down: #3a3a3d,
                        border_color_1: #4d4f52, border_color_2: #4d4f52
                    }
                }
            }
        }
        <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #2b2e30 } }
        empty = <ScMuted> { margin: { left: 12.0, top: 10.0 } }
        // Where there is no repository, the way to have one (#350).
        clone_repo = <Button> {
            visible: false,
            margin: { left: 12.0, top: 8.0 },
            text: "Clone Repository..."
            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #e7e7ea }
            draw_bg: {
                border_radius: 4.0, border_size: 1.0,
                color: #2b2b2d, color_hover: #343437, color_down: #3a3a3d,
                border_color_1: #4d4f52, border_color_2: #4d4f52
            }
        }
        list = <PortalList> {
            width: Fill, height: Fill,
            scroll_bar: <ScrollBar> {}
            ScRow = <ScRow> {}
        }
    }
}

/// The branch the model names when the folder is in no repository.
const NO_REPOSITORY: &str = "(no repository)";

/// The rows of the remote menu, in order.
///
/// As many as `crawrad_host::source_control::ShareWay::ALL`, which is what
/// decides how many the model sends.
const SHARES: [LiveId; 3] = [live_id!(share_0), live_id!(share_1), live_id!(share_2)];

/// The rows of the branch menu, in order.
///
/// As many as `crawrad_host::source_control::BRANCH_ROWS`, which is what
/// decides how many the model sends.
const BRANCHES: [LiveId; 12] = [
    live_id!(branch_0),
    live_id!(branch_1),
    live_id!(branch_2),
    live_id!(branch_3),
    live_id!(branch_4),
    live_id!(branch_5),
    live_id!(branch_6),
    live_id!(branch_7),
    live_id!(branch_8),
    live_id!(branch_9),
    live_id!(branch_10),
    live_id!(branch_11),
];

/// The rows of the history, in order.
///
/// As many as `crawrad_host::source_control::HISTORY_ROWS`, which is what
/// decides how many the model sends.
const COMMITS: [LiveId; 12] = [
    live_id!(commit_0),
    live_id!(commit_1),
    live_id!(commit_2),
    live_id!(commit_3),
    live_id!(commit_4),
    live_id!(commit_5),
    live_id!(commit_6),
    live_id!(commit_7),
    live_id!(commit_8),
    live_id!(commit_9),
    live_id!(commit_10),
    live_id!(commit_11),
];

/// The four rows of the commit menu, in order.
const WAYS: [LiveId; 4] = [
    live_id!(way_0),
    live_id!(way_1),
    live_id!(way_2),
    live_id!(way_3),
];

/// The badge of a letter: its ink and its background.
///
/// git's own letters, and the colours the rest of the IDE already uses for
/// the same three ideas — added green, changed amber, gone red.
fn badge(letter: &str) -> (Vec4, Vec4) {
    match letter {
        "A" => (
            vec4(0.624, 0.824, 0.549, 1.0),
            vec4(0.122, 0.200, 0.133, 1.0),
        ),
        "M" | "T" => (
            vec4(0.886, 0.729, 0.439, 1.0),
            vec4(0.204, 0.173, 0.110, 1.0),
        ),
        "D" => (
            vec4(0.949, 0.639, 0.627, 1.0),
            vec4(0.227, 0.133, 0.141, 1.0),
        ),
        "R" | "C" => (vec4(0.561, 0.722, 1.0, 1.0), vec4(0.110, 0.149, 0.227, 1.0)),
        // `U` is both untracked and unmerged, and neither is a change to
        // something that was there: plain grey, like the folders.
        _ => (
            vec4(0.718, 0.718, 0.729, 1.0),
            vec4(0.149, 0.161, 0.169, 1.0),
        ),
    }
}

/// The Source Control side view.
#[derive(Live, LiveHook, Widget)]
pub struct SourceControlView {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<ScRowParts>,
    #[rust]
    row_rects: Vec<(usize, Rect)>,
    /// Whether the Commit half may be pressed at all.
    ///
    /// The halves are hit areas, not Buttons, so there is no `set_enabled`
    /// to refuse the press for us.
    #[rust]
    can_commit: bool,
    /// The branch's whole name, while the button may be showing less of it.
    ///
    /// The head cuts the name to keep the row's other two controls on the
    /// panel; what an agent reads must still be the branch git is on.
    #[rust]
    branch: String,
}

/// How many characters of the branch name the head has room for.
///
/// Measured on the running IDE (09/12/2026) and not chosen. The head is one
/// row: the name, the control that reaches the remote, and Refresh. The
/// name asks for as much room as it wants, so a long one ate the row and
/// **pushed Refresh off the panel** -- `feat/the-panel-publishes-a-branch`
/// did exactly that, and a control that disappears when the name grows is
/// worse than a cut name.
///
/// The widest the remote control gets is `12 ahead, 12 behind`, so the room
/// left for the name is counted against that and not against `Remote`.
const BRANCH_ROOM: usize = 22;

/// The name, cut to what the head can show, with a mark where it was cut.
///
/// Characters and not bytes: a branch name may carry any of them, and
/// cutting a name in the middle of one panics.
fn branch_shown(name: &str) -> String {
    let count = name.chars().count();
    if count <= BRANCH_ROOM {
        return name.to_string();
    }
    // The END is what tells two branches apart -- `feat/the-panel-switches`
    // and `feat/the-panel-publishes` share everything else -- so the cut
    // takes from the FRONT.
    let keep: String = name.chars().skip(count - BRANCH_ROOM + 1).collect();
    format!("…{keep}")
}

impl Widget for SourceControlView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if act != SourceControlAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.row_rects.clear();
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            let holder = step.as_portal_list();
            let Some(mut list) = holder.borrow_mut() else {
                continue;
            };
            list.set_item_range(cx, 0, self.rows.len());
            while let Some(i) = list.next_visible_item(cx) {
                let Some((head, text, note, letter, folded, selected, staged, discardable)) =
                    self.rows.get(i)
                else {
                    continue;
                };
                let item = list.item(cx, i, live_id!(ScRow));
                let bg = match selected {
                    true => vec4(0.114, 0.176, 0.239, 1.0),
                    false => vec4(0.0, 0.0, 0.0, 0.0),
                };
                // A heading keeps its chevron and gets no letter; a file is
                // the other way about, and both sit on the same row so the
                // name of every file lines up with the name of its list.
                let indent = if *head { 10.0 } else { 24.0 };
                item.apply_over(
                    cx,
                    live! { draw_bg: { color: (bg) } face: { padding: { left: (indent) } } },
                );
                item.view(id!(face.words.chevron)).apply_over(
                    cx,
                    live! {
                        width: (if *head { 10.0 } else { 0.0 }),
                        draw_bg: { open: (if *folded { 0.0 } else { 1.0 }) }
                    },
                );
                let name = item.label(id!(face.words.name));
                name.set_text(cx, text);
                let weight = match head {
                    true => vec4(0.596, 0.596, 0.608, 1.0),
                    false => vec4(0.906, 0.906, 0.918, 1.0),
                };
                name.apply_over(cx, live! { draw_text: { color: (weight) } });
                // The heading's count is in its pill, not beside its title.
                item.label(id!(face.words.note))
                    .set_text(cx, if *head { "" } else { note });
                // A heading counts what is under it, in a pill on the right;
                // a file shows git's letter on the left. Neither row shows
                // both, so the two never fight for the same space.
                let pill = item.view(id!(face.marks.count));
                pill.set_visible(cx, *head);
                if *head {
                    pill.label(id!(many)).set_text(cx, note);
                }
                let badge_view = item.view(id!(face.words.letter));
                badge_view.set_visible(cx, !*head);
                if !*head {
                    let (ink, back) = badge(letter);
                    badge_view.apply_over(cx, live! { draw_bg: { color: (back) } });
                    let mark = badge_view.label(id!(mark));
                    mark.set_text(cx, letter);
                    mark.apply_over(cx, live! { draw_text: { color: (ink) } });
                }
                item.button(id!(face.marks.primary)).apply_over(
                    cx,
                    live! { draw_bg: { minus: (if *staged { 1.0 } else { 0.0 }) } },
                );
                // The model decides where a discard is offered at all: not on
                // what is staged (unstage it first -- one click, and the
                // reversible one) and not on a conflict (it is resolved).
                item.button(id!(face.marks.discard))
                    .set_visible(cx, *discardable);
                item.draw_all(cx, scope);
                let r = item.area().rect(cx);
                if r.size.x > 0.0 && r.size.y > 0.0 {
                    self.row_rects.push((i, r));
                }
            }
        }
        DrawStep::done()
    }
}

impl SourceControlView {
    /// Paints the head and the lists.
    /// Fills the menu of ways to reach the remote, and shows or hides it.
    ///
    /// The same shape as `set_ways`, down to the height trick: a hidden
    /// label still walks its line in this Makepad, so a row with no sentence
    /// gets a height of zero rather than `visible: false`.
    pub fn set_shares(&mut self, cx: &mut Cx, shares: &[ScShareParts], open: bool) {
        self.view.view(id!(shares)).set_visible(cx, open);
        for (i, slot) in SHARES.into_iter().enumerate() {
            let row = self.view.view(&[live_id!(shares), slot]);
            let Some((label, why)) = shares.get(i) else {
                row.set_visible(cx, false);
                continue;
            };
            row.set_visible(cx, open);
            row.label(id!(label)).set_text(cx, label);
            let ink = match why.is_empty() {
                true => vec4(0.906, 0.906, 0.918, 1.0),
                false => vec4(0.482, 0.482, 0.494, 1.0),
            };
            row.label(id!(label))
                .apply_over(cx, live! { draw_text: { color: (ink) } });
            let note = row.label(id!(warning));
            note.set_text(cx, why);
            match why.is_empty() {
                true => note.apply_over(cx, live! { height: 0.0, margin: 0.0 }),
                false => note.apply_over(cx, live! { height: Fit, margin: { top: 2.0 } }),
            }
        }
        self.redraw(cx);
    }

    /// Fills the menu of branches, and shows or hides it.
    ///
    /// `left_over` is what the rows had no room for, already worded by the
    /// model. It is given a height of zero rather than hidden, for the
    /// reason the warnings in the commit menu are: a hidden label here still
    /// walked its line and left a gap.
    pub fn set_branches(
        &mut self,
        cx: &mut Cx,
        branches: &[ScBranchParts],
        left_over: &str,
        open: bool,
    ) {
        self.view.view(id!(branches)).set_visible(cx, open);
        for (i, slot) in BRANCHES.into_iter().enumerate() {
            let row = self.view.view(&[live_id!(branches), slot]);
            let Some((name, here)) = branches.get(i) else {
                row.set_visible(cx, false);
                continue;
            };
            row.set_visible(cx, open);
            row.label(id!(label)).set_text(cx, name);
            // The one we are on is MARKED, not moved: a menu that reorders
            // itself as you switch makes the person hunt for the row they
            // just used.
            row.label(id!(here))
                .set_text(cx, if *here { "current" } else { "" });
        }
        let note = self.view.label(id!(branches.left_over));
        note.set_text(cx, left_over);
        match left_over.is_empty() {
            true => note.apply_over(cx, live! { height: 0.0, margin: 0.0 }),
            false => note.apply_over(cx, live! { height: Fit, margin: { left: 10.0, top: 2.0 } }),
        }
        self.redraw(cx);
    }

    /// Fills the history, and shows or hides it.
    ///
    /// `left_over` is the sentence under the rows, already worded by the
    /// model: what the twelve rows had no room for, or -- in a repository
    /// before its first commit -- that there is nothing to show. A zero
    /// height rather than hidden, for the reason the branch menu's is: a
    /// hidden label here still walked its line and left a gap.
    pub fn set_history(
        &mut self,
        cx: &mut Cx,
        commits: &[ScHistoryParts],
        left_over: &str,
        open: bool,
    ) {
        self.view.view(id!(history)).set_visible(cx, open);
        for (i, slot) in COMMITS.into_iter().enumerate() {
            let row = self.view.view(&[live_id!(history), slot]);
            let Some((hash, subject, who, lanes)) = commits.get(i) else {
                row.set_visible(cx, false);
                continue;
            };
            row.set_visible(cx, open);
            let lanes_ref = self.view.history_lanes(&[live_id!(history), slot]);
            lanes_ref.set_lanes(cx, lanes.clone());
            row.label(id!(top.hash)).set_text(cx, hash);
            row.label(id!(top.subject)).set_text(cx, subject);
            row.label(id!(who)).set_text(cx, who);
        }
        let note = self.view.label(id!(history.left_over));
        note.set_text(cx, left_over);
        match left_over.is_empty() {
            true => note.apply_over(cx, live! { height: 0.0, margin: 0.0 }),
            false => note.apply_over(cx, live! { height: Fit, margin: { left: 10.0, top: 2.0 } }),
        }
        self.redraw(cx);
    }

    /// Fills the menu of ways, and shows or hides it.
    pub fn set_ways(&mut self, cx: &mut Cx, ways: &[ScWayParts], open: bool) {
        self.view.view(id!(commit_bar.ways)).set_visible(cx, open);
        for (i, slot) in WAYS.into_iter().enumerate() {
            let row = self
                .view
                .view(&[live_id!(commit_bar), live_id!(ways), slot]);
            let Some((label, warning, enabled)) = ways.get(i) else {
                row.set_visible(cx, false);
                continue;
            };
            row.set_visible(cx, open);
            row.label(id!(label)).set_text(cx, label);
            let ink = match enabled {
                true => vec4(0.906, 0.906, 0.918, 1.0),
                false => vec4(0.482, 0.482, 0.494, 1.0),
            };
            row.label(id!(label))
                .apply_over(cx, live! { draw_text: { color: (ink) } });
            // Height and not only `visible`: a hidden label still walked its
            // line here, and four of them turned the menu into a column of
            // gaps. Measured on the running IDE.
            let note = row.label(id!(warning));
            note.set_text(cx, warning);
            match warning.is_empty() {
                true => note.apply_over(cx, live! { height: 0.0, margin: 0.0 }),
                false => note.apply_over(cx, live! { height: Fit, margin: { top: 2.0 } }),
            }
        }
        self.redraw(cx);
    }

    pub fn set_view(&mut self, cx: &mut Cx, head: ScHeadParts, rows: Vec<ScRowParts>) {
        let (branch, tracking, why, can_commit, empty, question) = head;
        self.branch = branch.clone();
        self.view
            .button(id!(header.branch_open))
            .set_text(cx, &branch_shown(&branch));
        // Level with the upstream there is nothing to report, and the model
        // sends an empty string for it -- but the control that reaches the
        // remote must not disappear when there is nothing to say, or Pull
        // becomes unreachable exactly when it is the only thing left to do.
        let remote = match tracking.is_empty() {
            true => "Remote".to_string(),
            false => tracking.clone(),
        };
        self.view
            .button(id!(header.shares_open))
            .set_text(cx, &remote);
        self.view.label(id!(commit_bar.why)).set_text(cx, &why);
        // One control, one shade: the skin is the whole shape, so a greyed
        // Commit can never be drawn half orange.
        self.can_commit = can_commit;
        let shade = match can_commit {
            true => vec4(0.871, 0.353, 0.169, 1.0),
            false => vec4(0.208, 0.208, 0.216, 1.0),
        };
        self.view
            .view(id!(commit_bar.commit_row.skin))
            .apply_over(cx, live! { draw_bg: { color: (shade) } });
        // The box says what the keystroke does. It used to name the branch
        // as well -- a commit on the wrong branch is a real mistake -- but
        // the sentence did not fit the box: it was cut mid-name and left a
        // second line holding the rest, which is how a panel looks broken.
        // The branch is one row above, always drawn and no longer able to
        // push anything off the head, so this says the keystroke alone.
        let on = match branch.starts_with('(') {
            true => "Message".to_string(),
            false => "Message (Ctrl+Enter to commit)".to_string(),
        };
        self.view
            .text_input(id!(message))
            .apply_over(cx, live! { empty_text: (on) });
        let bar = self.view.view(id!(question_bar));
        bar.set_visible(cx, !question.is_empty());
        bar.label(id!(question)).set_text(cx, &question);
        self.view
            .button(id!(clone_repo))
            .set_visible(cx, branch == NO_REPOSITORY);
        let label = self.view.label(id!(empty));
        label.set_text(cx, &empty);
        label.set_visible(cx, !empty.is_empty());
        self.rows = rows;
        self.view.portal_list(id!(list)).redraw(cx);
        self.redraw(cx);
    }

    /// Writes the message box, for a caller that changed it elsewhere.
    pub fn set_message(&mut self, cx: &mut Cx, message: &str) {
        let field = self.view.text_input(id!(message));
        // Only when it changed: writing over what is being typed moves the caret.
        if field.text() != message {
            field.set_text(cx, message);
        }
    }

    /// What the user did this frame.
    pub fn action(&mut self, actions: &Actions) -> SourceControlAction {
        for a in actions {
            if let Some(w) = a.downcast_ref::<WidgetAction>()
                && w.widget_uid == self.widget_uid()
                && let Some(act) = w.action.downcast_ref::<SourceControlAction>()
            {
                return act.clone();
            }
        }
        if self.view.button(id!(header.refresh)).clicked(actions) {
            return SourceControlAction::Refresh;
        }
        if self.view.button(id!(clone_repo)).clicked(actions) {
            return SourceControlAction::Clone;
        }
        if self.view.button(id!(header.branch_open)).clicked(actions) {
            return SourceControlAction::BranchMenu;
        }
        if self.view.button(id!(header.shares_open)).clicked(actions) {
            return SourceControlAction::SharesMenu;
        }
        if self.view.button(id!(header.history_open)).clicked(actions) {
            return SourceControlAction::HistoryMenu;
        }
        for (i, slot) in SHARES.into_iter().enumerate() {
            let row = self.view.view(&[live_id!(shares), slot]);
            if row.finger_up(actions).is_some_and(|f| f.is_over) {
                return SourceControlAction::Share(i);
            }
        }
        if self
            .view
            .view(id!(branches.find_row.face.start))
            .finger_up(actions)
            .is_some_and(|f| f.is_over)
        {
            return SourceControlAction::StartBranch;
        }
        // Enter in the box starts the branch: the box is one line, and the
        // name has just been typed into it.
        let find = self.view.text_input(id!(branches.find_row.face.find));
        if find.returned(actions).is_some() {
            return SourceControlAction::StartBranch;
        }
        if let Some(text) = find.changed(actions) {
            return SourceControlAction::FindBranch(text);
        }
        for (i, slot) in BRANCHES.into_iter().enumerate() {
            let row = self.view.view(&[live_id!(branches), slot]);
            if row.finger_up(actions).is_some_and(|f| f.is_over) {
                return SourceControlAction::SwitchTo(i);
            }
        }
        // The halves of the Commit control are hit areas inside its skin,
        // the same shape the menu rows have. A press on a Commit that is
        // refused does nothing: the sentence saying why is already drawn
        // under it, so there is nothing for the press to add.
        let halves = id!(commit_bar.commit_row.halves);
        if self
            .view
            .view(&[halves[0], halves[1], halves[2], live_id!(commit)])
            .finger_up(actions)
            .is_some_and(|f| f.is_over)
        {
            if self.can_commit {
                return SourceControlAction::Commit;
            }
            return SourceControlAction::None;
        }
        if self
            .view
            .view(&[halves[0], halves[1], halves[2], live_id!(ways_open)])
            .finger_up(actions)
            .is_some_and(|f| f.is_over)
        {
            return SourceControlAction::WaysMenu;
        }
        for (i, slot) in WAYS.into_iter().enumerate() {
            let row = self
                .view
                .view(&[live_id!(commit_bar), live_id!(ways), slot]);
            if row.finger_up(actions).is_some_and(|f| f.is_over) {
                return SourceControlAction::CommitWay(i);
            }
        }
        let yes = id!(question_bar.answers.discard_now);
        if self.view.button(yes).clicked(actions) {
            return SourceControlAction::DiscardNow;
        }
        if self
            .view
            .button(id!(question_bar.answers.keep))
            .clicked(actions)
        {
            return SourceControlAction::Keep;
        }
        // Both, and not only the one the reference uses: the box is a
        // single line, so Enter alone is the obvious gesture here, and
        // Ctrl+Enter is the one already in the person's fingers.
        if self
            .view
            .text_input(id!(message))
            .returned(actions)
            .is_some()
        {
            return SourceControlAction::Commit;
        }
        if let Some(text) = self.view.text_input(id!(message)).changed(actions) {
            return SourceControlAction::Message(text);
        }
        let list = self.view.portal_list(id!(list));
        for (i, item) in list.items_with_actions(actions) {
            // The two buttons are read BEFORE the row, because they sit on
            // top of it: a click on `+` is also a click on the row.
            if item.button(id!(face.marks.primary)).clicked(actions) {
                return SourceControlAction::Primary(i);
            }
            if item.button(id!(face.marks.discard)).clicked(actions) {
                return SourceControlAction::Discard(i);
            }
            if !item.button(id!(btn)).clicked(actions) {
                continue;
            }
            return match self.rows.get(i).is_some_and(|row| row.0) {
                true => SourceControlAction::Fold(i),
                false => SourceControlAction::Open(i),
            };
        }
        SourceControlAction::None
    }

    /// Where each visible row was drawn during the last frame.
    pub fn captured_rects(&self) -> Vec<(usize, Rect)> {
        self.row_rects.clone()
    }

    /// How many lines the panel is holding.
    pub fn rows_count(&self) -> usize {
        self.rows.len()
    }

    /// The panel as the MCP reads it.
    pub fn rows_json_with_rects(&self, rects: &[(usize, [f64; 4])]) -> String {
        let rows: Vec<serde_json::Value> = self
            .rows
            .iter()
            .enumerate()
            .map(
                |(i, (head, text, note, letter, folded, selected, staged, discardable))| {
                    let rect = rects.iter().find(|(n, _)| *n == i).map(|(_, r)| *r);
                    serde_json::json!({
                        "head": head,
                        "text": text,
                        "note": note,
                        "letter": letter,
                        "folded": folded,
                        "selected": selected,
                        "staged": staged,
                        "discardable": discardable,
                        "rect": rect,
                    })
                },
            )
            .collect();
        serde_json::json!({
            "branch": self.branch.clone(),
            "tracking": self.view.button(id!(header.shares_open)).text(),
            "why": self.view.label(id!(commit_bar.why)).text(),
            "empty": self.view.label(id!(empty)).text(),
            "question": self.view.view(id!(question_bar)).label(id!(question)).text(),
            "message": self.view.text_input(id!(message)).text(),
            "rows": rows,
        })
        .to_string()
    }
}

impl SourceControlViewRef {
    pub fn set_view(&self, cx: &mut Cx, head: ScHeadParts, rows: Vec<ScRowParts>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, head, rows);
        }
    }

    pub fn set_ways(&self, cx: &mut Cx, ways: &[ScWayParts], open: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_ways(cx, ways, open);
        }
    }

    pub fn set_shares(&self, cx: &mut Cx, shares: &[ScShareParts], open: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_shares(cx, shares, open);
        }
    }

    pub fn set_branches(
        &self,
        cx: &mut Cx,
        branches: &[ScBranchParts],
        left_over: &str,
        open: bool,
    ) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_branches(cx, branches, left_over, open);
        }
    }

    pub fn set_history(
        &self,
        cx: &mut Cx,
        commits: &[ScHistoryParts],
        left_over: &str,
        open: bool,
    ) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_history(cx, commits, left_over, open);
        }
    }

    /// What the branch box holds, for the view to keep in step with the
    /// model after a switch clears it.
    pub fn set_find_branch(&self, cx: &mut Cx, text: &str) {
        if let Some(inner) = self.borrow() {
            let find = inner.view.text_input(id!(branches.find_row.face.find));
            if find.text() != text {
                find.set_text(cx, text);
            }
        }
    }

    pub fn set_message(&self, cx: &mut Cx, message: &str) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_message(cx, message);
        }
    }

    pub fn action(&self, actions: &Actions) -> SourceControlAction {
        self.borrow_mut()
            .map(|mut inner| inner.action(actions))
            .unwrap_or(SourceControlAction::None)
    }

    /// Where each visible row was drawn during the last frame.
    pub fn captured_rects(&self) -> Vec<(usize, Rect)> {
        self.borrow()
            .map(|inner| inner.captured_rects())
            .unwrap_or_default()
    }

    /// The list itself, for a caller that measures geometry.
    pub fn portal_list(&self) -> PortalListRef {
        match self.borrow() {
            Some(inner) => inner.view.portal_list(id!(list)),
            None => PortalListRef::default(),
        }
    }

    pub fn rows_count(&self) -> usize {
        self.borrow().map(|inner| inner.rows_count()).unwrap_or(0)
    }

    pub fn rows_json_with_rects(&self, rects: &[(usize, [f64; 4])]) -> String {
        self.borrow()
            .map(|inner| inner.rows_json_with_rects(rects))
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "test/source_control_view/test.rs"]
mod tests;
