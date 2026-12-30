//! The Data Explorer's "Connect to a database" dialog (#298): a modal card over
//! the grid panel. It only draws [`ConnectView`] and turns gestures into
//! [`Command`]s; the state, the test and the saving live in `crawrad-host`.
//!
//! Every message (a field that fails the check, a test result, a keychain
//! problem) comes out in the MESSAGES strip at the bottom, never next to a field.

use crawrad_data_view::{Command, ConnectField, ConnectKindView, ConnectView, Tone};
use makepad_widgets::*;

/// How many message lines the strip shows: the newest ones.
pub const CONNECT_MESSAGE_LINES: usize = 4;

/// The kinds in the order of the segmented row.
pub const CONNECT_KINDS: [ConnectKindView; 5] = [
    ConnectKindView::Sqlite,
    ConnectKindView::Postgres,
    ConnectKindView::MySql,
    ConnectKindView::SqlServer,
    ConnectKindView::Firebird,
];

/// The text fields and the path of their input in the dialog.
const FIELDS: [(ConnectField, &[LiveId]); 7] = [
    (ConnectField::Name, id!(card.body.name_row.name_input)),
    (
        ConnectField::File,
        id!(card.body.sqlite_fields.file_row.file_input),
    ),
    (
        ConnectField::Host,
        id!(card.body.server_fields.host_row.host_input),
    ),
    (
        ConnectField::Port,
        id!(card.body.server_fields.host_row.port_input),
    ),
    (
        ConnectField::Database,
        id!(card.body.server_fields.database_row.database_input),
    ),
    (
        ConnectField::User,
        id!(card.body.server_fields.user_row.user_input),
    ),
    (
        ConnectField::Password,
        id!(card.body.server_fields.password_row.password_input),
    ),
];

const KIND_BUTTONS: [&[LiveId]; 5] = [
    id!(card.body.kind_row.kinds.kind_sqlite),
    id!(card.body.kind_row.kinds.kind_postgres),
    id!(card.body.kind_row.kinds.kind_mysql),
    id!(card.body.kind_row.kinds.kind_sqlserver),
    id!(card.body.kind_row.kinds.kind_firebird),
];

const MESSAGE_LABELS: [&[LiveId]; CONNECT_MESSAGE_LINES] = [
    id!(card.messages_wrap.msg_0),
    id!(card.messages_wrap.msg_1),
    id!(card.messages_wrap.msg_2),
    id!(card.messages_wrap.msg_3),
];

/// The value `view` holds for `field`; the password is never in a view.
pub fn field_value(view: &ConnectView, field: ConnectField) -> Option<&str> {
    Some(match field {
        ConnectField::Name => &view.name,
        ConnectField::File => &view.file,
        ConnectField::Host => &view.host,
        ConnectField::Port => &view.port,
        ConnectField::Database => &view.database,
        ConnectField::User => &view.user,
        ConnectField::Password => return None,
    })
}

/// The lines the strip shows for `view`: the newest [`CONNECT_MESSAGE_LINES`],
/// or one dim hint when there is none yet.
pub fn strip_lines(view: &ConnectView) -> Vec<(String, Tone)> {
    if view.messages.is_empty() {
        return vec![(
            "Test the connection or press Connect.".to_string(),
            Tone::Normal,
        )];
    }
    let skip = view.messages.len().saturating_sub(CONNECT_MESSAGE_LINES);
    view.messages[skip..]
        .iter()
        .map(|m| (m.format_line(), m.tone))
        .collect()
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    // The approved drawing: a 92 px label on the left of every field.
    ConnectLabel = <Label> {
        width: 92.0, height: Fit,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #a5a8ad }
    }

    // No placeholder text: Makepad 1.0 paints it in the typed text's colour.
    ConnectInput = <TextInput> {
        width: Fill, height: Fit,
        padding: { left: 9.0, right: 9.0, top: 7.0, bottom: 7.0 },
        empty_text: ""
        draw_bg: {
            border_radius: 4.0,
            color: #x151618, color_hover: #x151618, color_focus: #x151618,
            color_down: #x151618, color_empty: #x151618,
            border_color_1: #x3a3c41, border_color_2: #x3a3c41,
            border_color_1_hover: #x4a4d52, border_color_2_hover: #x4a4d52,
            border_color_1_focus: #e8622c, border_color_2_focus: #e8622c,
            border_color_1_empty: #x3a3c41, border_color_2_empty: #x3a3c41,
        }
        draw_text: {
            color: #d4d6d9, color_hover: #d4d6d9, color_focus: #ffffff,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
    }

    ConnectBtn = <Button> {
        width: Fit, height: 30.0,
        padding: { left: 13.0, right: 13.0 },
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #d4d6d9 color_hover: #ffffff }
        draw_bg: { border_radius: 4.0, border_size: 1.0, color: #x2c2d31, color_hover: #x34363a, color_down: #x3a3c41, border_color_1: #x3a3c41, border_color_2: #x3a3c41 }
    }

    // One segment of the Kind row; `active` fills the chosen one with the accent.
    ConnectKindBtn = <Button> {
        width: Fit, height: 28.0,
        padding: { left: 12.0, right: 12.0 },
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #c9cbce color_hover: #ffffff }
        draw_bg: {
            instance active: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y);
                let base = mix(#x2c2d31, #x34363a, self.hover);
                sdf.fill(mix(base, #e8622c, self.active));
                // The 1 px divider on the right of every segment.
                if self.pos.x * self.rect_size.x > self.rect_size.x - 1.0 {
                    return #x3a3c41;
                }
                return sdf.result;
            }
        }
    }

    // A drawn ✕: the UI font has no glyph for it.
    pub GridCloseXBtn = <Button> {
        width: 14.0, height: 14.0, padding: 0.0, margin: 0.0, text: ""
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                sdf.move_to(c.x - 3.0, c.y - 3.0);
                sdf.line_to(c.x + 3.0, c.y + 3.0);
                sdf.move_to(c.x + 3.0, c.y - 3.0);
                sdf.line_to(c.x - 3.0, c.y + 3.0);
                sdf.stroke(mix(#x8d9095, #ffffff, self.hover), 1.3);
                return sdf.result;
            }
        }
    }

    ConnectRow = <View> {
        width: Fill, height: Fit,
        flow: Right, align: { y: 0.5 },
        spacing: 12.0,
    }

    ConnectRule = <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #x2e3034 } }

    // A long database error wraps instead of being cut.
    ConnectMessage = <Label> {
        width: Fill, height: Fit,
        margin: { top: 2.0, bottom: 2.0 },
        draw_text: {
            wrap: Word,
            text_style: <THEME_FONT_CODE> { font_size: 9.0 }
            color: #d4d6d9
        }
        text: ""
    }

    pub DataConnectView = {{DataConnectView}} {
        visible: false,
        width: Fill, height: Fill,
        flow: Overlay,
        align: { x: 0.5, y: 0.5 },

        backdrop = <View> {
            width: Fill, height: Fill,
            show_bg: true,
            draw_bg: { color: #x00000080 }
        }

        card = <RoundedView> {
            width: 560.0, height: Fit,
            flow: Down,
            show_bg: true,
            draw_bg: { color: #x232427, border_radius: 8.0, border_size: 1.0, border_color: #x3a3c41 }

            title_row = <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 },
                padding: { left: 18.0, right: 14.0, top: 14.0, bottom: 14.0 },
                title_lbl = <Label> {
                    width: Fill, height: Fit,
                    draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 11.0 } color: #e6e7e9 }
                    text: "Connect to a database"
                }
                close_btn = <GridCloseXBtn> { width: 24.0, height: 24.0 }
            }
            <ConnectRule> {}

            body = <View> {
                width: Fill, height: Fit,
                flow: Down, spacing: 14.0,
                padding: { left: 18.0, right: 18.0, top: 16.0, bottom: 16.0 },

                kind_row = <ConnectRow> {
                    <ConnectLabel> { text: "Kind" }
                    kinds = <RoundedView> {
                        width: Fit, height: Fit,
                        flow: Right,
                        padding: 1.0,
                        show_bg: true,
                        draw_bg: { color: #x3a3c41, border_radius: 5.0 }
                        kind_sqlite = <ConnectKindBtn> { text: "SQLite" }
                        kind_postgres = <ConnectKindBtn> { text: "PostgreSQL" }
                        kind_mysql = <ConnectKindBtn> { text: "MySQL" }
                        kind_sqlserver = <ConnectKindBtn> { text: "SQL Server" }
                        kind_firebird = <ConnectKindBtn> { text: "Firebird" }
                    }
                }

                name_row = <ConnectRow> {
                    <ConnectLabel> { text: "Name" }
                    name_input = <ConnectInput> {}
                }

                sqlite_fields = <View> {
                    width: Fill, height: Fit,
                    flow: Down, spacing: 14.0,
                    file_row = <ConnectRow> {
                        <ConnectLabel> { text: "File" }
                        file_input = <ConnectInput> {}
                        browse_btn = <ConnectBtn> { text: "Browse…" }
                    }
                }

                server_fields = <View> {
                    visible: false,
                    width: Fill, height: Fit,
                    flow: Down, spacing: 14.0,
                    host_row = <ConnectRow> {
                        <ConnectLabel> { text: "Host" }
                        host_input = <ConnectInput> {}
                        <Label> {
                            width: Fit, height: Fit,
                            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #a5a8ad }
                            text: "Port"
                        }
                        port_input = <ConnectInput> { width: 64.0 }
                    }
                    database_row = <ConnectRow> {
                        <ConnectLabel> { text: "Database" }
                        database_input = <ConnectInput> {}
                    }
                    user_row = <ConnectRow> {
                        <ConnectLabel> { text: "User" }
                        user_input = <ConnectInput> {}
                    }
                    password_row = <ConnectRow> {
                        <ConnectLabel> { text: "Password" }
                        password_input = <ConnectInput> { is_password: true }
                    }
                    remember_row = <View> {
                        width: Fill, height: Fit,
                        padding: { left: 104.0 },
                        remember_chk = <CheckBox> {
                            width: Fit, height: Fit,
                            text: "Remember the password in the OS keychain"
                        }
                    }
                }

                url_row = <View> {
                    width: Fill, height: Fit,
                    padding: { left: 104.0 },
                    url_box = <RoundedView> {
                        width: Fill, height: Fit,
                        flow: Down, spacing: 3.0,
                        padding: { left: 10.0, right: 10.0, top: 8.0, bottom: 8.0 },
                        show_bg: true,
                        draw_bg: { color: #x1b1c1e, border_radius: 4.0, border_size: 1.0, border_color: #x2e3034 }
                        url_lbl = <Label> {
                            width: Fill, height: Fit,
                            draw_text: { text_style: <THEME_FONT_CODE> { font_size: 8.5 } color: #a5a8ad }
                            text: ""
                        }
                        note_lbl = <Label> {
                            width: Fill, height: Fit,
                            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #x8d9095 }
                            text: ""
                        }
                    }
                }
            }

            <ConnectRule> {}
            // A fixed height: the card must not move while messages arrive.
            messages_wrap = <View> {
                width: Fill, height: 124.0,
                flow: Down,
                padding: { left: 18.0, right: 18.0, top: 8.0, bottom: 8.0 },
                show_bg: true,
                draw_bg: { color: #x1b1c1e }
                <Label> {
                    width: Fit, height: Fit,
                    margin: { bottom: 4.0 },
                    draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 7.5 } color: #a5a8ad }
                    text: "MESSAGES"
                }
                msg_0 = <ConnectMessage> {}
                msg_1 = <ConnectMessage> {}
                msg_2 = <ConnectMessage> {}
                msg_3 = <ConnectMessage> {}
            }
            <ConnectRule> {}

            buttons = <View> {
                width: Fill, height: Fit,
                flow: Right, spacing: 8.0, align: { y: 0.5 },
                padding: { left: 18.0, right: 18.0, top: 12.0, bottom: 12.0 },
                test_btn = <ConnectBtn> { text: "Test connection" }
                <View> { width: Fill, height: 1.0 }
                cancel_btn = <ConnectBtn> { padding: { left: 14.0, right: 14.0 }, text: "Cancel" }
                connect_btn = <ConnectBtn> {
                    padding: { left: 16.0, right: 16.0 },
                    text: "Connect"
                    draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.0 } color: #ffffff color_hover: #ffffff }
                    draw_bg: { color: #e8622c, color_hover: #ff7a45, color_down: #c9521f, border_size: 0.0, border_color_1: #e8622c, border_color_2: #e8622c }
                }
            }
        }
    }
}

/// Actions the dialog emits; the grid forwards them to the host.
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum ConnectWidgetAction {
    Cmd(Command),
    None,
}

/// The modal "Connect to a database" card.
#[derive(Live, LiveHook, Widget)]
pub struct DataConnectView {
    #[deref]
    view: View,
    #[rust]
    data: Option<ConnectView>,
    /// The name input takes the keyboard after the first draw of an opening.
    #[rust]
    focus_name: bool,
}

impl Widget for DataConnectView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.data.is_none() {
            return;
        }
        if let Event::KeyDown(ke) = event
            && ke.key_code == KeyCode::Escape
        {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                ConnectWidgetAction::Cmd(Command::ConnectCancel),
            );
            return;
        }
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        if let Some(cmd) = self.gesture(&actions) {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                ConnectWidgetAction::Cmd(cmd),
            );
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)?;
        if std::mem::take(&mut self.focus_name) {
            self.view
                .text_input(id!(card.body.name_row.name_input))
                .set_key_focus(cx);
        }
        DrawStep::done()
    }
}

impl DataConnectView {
    /// Shows `data` (`None` hides the dialog). An input is rewritten only when
    /// its text differs from the view, so typing is never disturbed; the
    /// password input is cleared each time the dialog opens.
    pub fn set_view(&mut self, cx: &mut Cx, data: Option<ConnectView>) {
        let opening = self.data.is_none() && data.is_some();
        self.view.set_visible(cx, data.is_some());
        let Some(view) = &data else {
            self.data = None;
            self.redraw(cx);
            return;
        };
        for (field, path) in FIELDS {
            let input = self.view.text_input(path);
            match field_value(view, field) {
                Some(value) if input.text() != value => input.set_text(cx, value),
                None if opening => input.set_text(cx, ""),
                _ => {}
            }
        }
        let sqlite = view.kind == ConnectKindView::Sqlite;
        self.view
            .view(id!(card.body.sqlite_fields))
            .set_visible(cx, sqlite);
        self.view
            .view(id!(card.body.server_fields))
            .set_visible(cx, !sqlite);
        for (kind, path) in CONNECT_KINDS.iter().zip(KIND_BUTTONS) {
            let active = if *kind == view.kind { 1.0 } else { 0.0 };
            self.view
                .button(path)
                .apply_over(cx, live! { draw_bg: { active: (active) } });
        }
        let remember = self
            .view
            .check_box(id!(card.body.server_fields.remember_row.remember_chk));
        if remember.active(cx) != view.remember {
            remember.set_active(cx, view.remember);
        }
        self.view
            .label(id!(card.body.url_row.url_box.url_lbl))
            .set_text(cx, &view.url_preview);
        self.view
            .label(id!(card.body.url_row.url_box.note_lbl))
            .set_text(cx, &view.note);
        let lines = strip_lines(view);
        let dim = vec4(0.435, 0.451, 0.471, 1.0); // #6f7378
        for (i, path) in MESSAGE_LABELS.into_iter().enumerate() {
            let label = self.view.label(path);
            let (text, color) = match lines.get(i) {
                Some((text, tone)) => {
                    let color = match tone {
                        _ if view.messages.is_empty() => dim,
                        Tone::Normal => vec4(0.843, 0.851, 0.863, 1.0), // #d7d9dc
                        Tone::Error => vec4(1.0, 0.706, 0.690, 1.0),    // #ffb4b0
                        Tone::Warning => vec4(1.0, 0.702, 0.561, 1.0),  // #ffb38f
                    };
                    (text.as_str(), color)
                }
                None => ("", dim),
            };
            label.set_text(cx, text);
            label.apply_over(cx, live! { draw_text: { color: (color) } });
        }
        for path in [id!(card.buttons.test_btn), id!(card.buttons.connect_btn)] {
            self.view.button(path).set_enabled(cx, !view.busy);
        }
        self.focus_name |= opening;
        self.data = data;
        self.redraw(cx);
    }

    fn gesture(&self, actions: &Actions) -> Option<Command> {
        let clicked = |path: &[LiveId]| self.view.button(path).clicked(actions);
        if clicked(id!(card.title_row.close_btn)) || clicked(id!(card.buttons.cancel_btn)) {
            return Some(Command::ConnectCancel);
        }
        if clicked(id!(card.buttons.test_btn)) {
            return Some(Command::ConnectTest);
        }
        if clicked(id!(card.buttons.connect_btn)) {
            return Some(Command::ConnectSubmit);
        }
        if clicked(id!(card.body.sqlite_fields.file_row.browse_btn)) {
            return Some(Command::ConnectBrowse);
        }
        for (kind, path) in CONNECT_KINDS.iter().zip(KIND_BUTTONS) {
            if clicked(path) {
                return Some(Command::ConnectSetKind(*kind));
            }
        }
        if let Some(on) = self
            .view
            .check_box(id!(card.body.server_fields.remember_row.remember_chk))
            .changed(actions)
        {
            return Some(Command::ConnectSetRemember(on));
        }
        for (field, path) in FIELDS {
            let input = self.view.text_input(path);
            if let Some(value) = input.changed(actions) {
                return Some(Command::ConnectSetField { field, value });
            }
            if input.returned(actions).is_some() {
                return Some(Command::ConnectSubmit);
            }
        }
        None
    }

    /// The command the dialog emitted among `actions`, if any.
    pub fn command(&self, actions: &Actions) -> Option<Command> {
        actions.iter().find_map(|a| {
            let w = a.downcast_ref::<WidgetAction>()?;
            if w.widget_uid != self.widget_uid() {
                return None;
            }
            match w.action.downcast_ref::<ConnectWidgetAction>()? {
                ConnectWidgetAction::Cmd(cmd) => Some(cmd.clone()),
                ConnectWidgetAction::None => None,
            }
        })
    }
}
