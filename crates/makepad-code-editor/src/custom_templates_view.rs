//! View widget for the New Project dialog's Custom Templates mode.
//!
//! Draws the installed `cargo-generate` templates list, install input,
//! placeholder questions list, and refusal message, emitting
//! [`CustomTemplatesAction`] for the model in `crawrad_project`.

use makepad_widgets::*;

/// `(installed_rows, selected_index, question_rows, gallery_rows, refusal, detail)`.
///
/// `detail` is `(title, category, description, tree)`.
pub type CustomTemplatesParts = (
    Vec<(String, String, String)>,
    Option<usize>,
    Vec<(String, String, String)>,
    Vec<(String, String, String, bool)>,
    Option<String>,
    (String, String, String, String),
);

/// User interaction emitted by [`CustomTemplatesView`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum CustomTemplatesAction {
    None,
    Select(usize),
    Remove(usize),
    Install(String),
    Answer(usize, String),
    RefreshGallery,
    InstallFromGallery(usize),
    SaveFromProject,
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::form_check_view::*;

    CustomRow = <View> {
        width: Fill, height: Fit,
        flow: Right, align: { y: 0.5 },
        padding: { left: 10.0, right: 10.0, top: 6.0, bottom: 6.0 },
        spacing: 8.0,
        show_bg: true,
        draw_bg: {
            color: #182232
            instance picked: 0.0
            uniform picked_color: #203048
            fn pixel(self) -> vec4 {
                return mix(self.color, self.picked_color, self.picked);
            }
        }
        <View> {
            width: Fill, height: Fit,
            flow: Overlay,
            <View> {
                width: Fill, height: Fit,
                flow: Down, spacing: 2.0,
                <View> {
                    width: Fill, height: Fit,
                    flow: Right, align: { y: 0.5 }, spacing: 8.0,
                    name = <CheckText> { width: Fit, draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.0 } } }
                    category = <CheckMuted> { width: Fit }
                }
                description = <CheckMuted> { width: Fill }
            }
            hit = <Button> {
                width: Fill, height: Fill, text: ""
                draw_bg: { color: #00000000, color_hover: #ffffff0a, color_down: #ffffff14, border_size: 0.0 }
            }
        }
        remove = <Button> {
            width: Fit, height: 22.0, padding: { left: 8.0, right: 8.0 },
            text: "Remove",
            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } color: #8d9093 color_hover: #f0a39c }
            draw_bg: { border_radius: 3.0, border_size: 0.0, color: #00000000, color_hover: #3a2626, color_down: #3a2626 }
        }
    }

    QuestionRow = <View> {
        width: Fill, height: Fit,
        flow: Down, spacing: 2.0,
        padding: { bottom: 6.0 },
        // The hint beside the prompt: under the answer it fell below the
        // list's edge and was never seen.
        heading = <View> {
            width: Fill, height: Fit,
            flow: Right, spacing: 8.0, align: { y: 0.5 },
            prompt = <CheckText> { width: Fit, draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } } }
            hint = <CheckMuted> { width: Fit, height: Fit, draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 7.5 } } }
        }
        answer = <TextInput> { width: Fill, height: 24.0 }
    }

    GalleryRow = <View> {
        width: Fill, height: Fit,
        flow: Right, align: { y: 0.5 },
        padding: { left: 10.0, right: 10.0, top: 6.0, bottom: 6.0 },
        spacing: 8.0,
        show_bg: true,
        draw_bg: { color: #182232 }
        <View> {
            width: Fill, height: Fit,
            flow: Down, spacing: 2.0,
            <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 }, spacing: 8.0,
                name = <CheckText> { width: Fit, draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.0 } } }
                category = <CheckMuted> { width: Fit }
            }
            description = <CheckMuted> { width: Fill }
        }
        install = <Button> {
            width: Fit, height: 22.0, padding: { left: 8.0, right: 8.0 },
            text: "Install",
            draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
        }
    }

    pub CustomTemplatesView = {{CustomTemplatesView}} {
        width: Fill, height: Fill,
        flow: Right, spacing: 14.0,
        <View> {
            width: Fill, height: Fill,
            flow: Down, spacing: 6.0,
            installed_header = <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 }, spacing: 8.0,
                <CheckText> {
                    width: Fill, height: Fit,
                    draw_text: { color: #a5a8ad, text_style: <THEME_FONT_BOLD> { font_size: 11.0 } }
                    text: "INSTALLED"
                }
                save_from_project = <Button> {
                    width: Fit, height: 22.0, padding: { left: 4.0, right: 4.0 },
                    text: "+ From the open project…"
                    draw_text: {
                        text_style: <THEME_FONT_REGULAR> { font_size: 8.5 }
                        color: #e8622c
                        color_hover: #ff7e47
                        color_down: #c94e1f
                    }
                    draw_bg: {
                        color: #00000000
                        color_hover: #ffffff0a
                        color_down: #ffffff14
                        border_size: 0.0
                    }
                }
            }
            list = <PortalList> {
                width: Fill, height: Fill,
                scroll_bar: <ScrollBar> {}
                CustomRow = <CustomRow> {}
            }
            <View> {
                width: Fill, height: 1.0,
                show_bg: true,
                draw_bg: { color: #232f42 }
            }
            gallery_header = <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 }, spacing: 8.0,
                <CheckText> {
                    width: Fill, height: Fit,
                    draw_text: { color: #a5a8ad, text_style: <THEME_FONT_BOLD> { font_size: 11.0 } }
                    text: "GALLERY"
                }
                refresh = <Button> {
                    width: Fit, height: 22.0, padding: { left: 8.0, right: 8.0 },
                    text: "Refresh",
                    draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
                }
            }
            gallery = <PortalList> {
                width: Fill, height: 140.0,
                scroll_bar: <ScrollBar> {}
                GalleryRow = <GalleryRow> {}
            }
            install_row = <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 }, spacing: 6.0,
                install_box = <TextInput> {
                    width: Fill, height: 26.0,
                    empty_text: "Git url or folder of a cargo-generate template"
                }
                install = <Button> {
                    width: Fit, height: 26.0, padding: { left: 10.0, right: 10.0 },
                    text: "Install"
                }
            }
            refusal = <CheckText> {
                width: Fill, height: Fit,
                draw_text: { color: #f0a39c, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
                text: ""
            }
        }
        <View> {
            width: 330.0, height: Fill,
            flow: Down, spacing: 6.0,
            padding: { right: 6.0 },
            <RoundedView> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 },
                padding: { left: 10.0, right: 10.0, top: 6.0, bottom: 6.0 },
                spacing: 10.0,
                draw_bg: {
                    color: #182232
                    border_radius: 4.0
                    border_size: 1.0
                    border_color: #232f42
                }
                <RoundedView> {
                    width: 38.0, height: 38.0,
                    align: { x: 0.5, y: 0.5 },
                    draw_bg: { color: #1e2a3c, border_radius: 4.0 }
                    <CheckText> {
                        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 14.0 } }
                        text: "📦"
                    }
                }
                <View> {
                    width: Fill, height: Fit,
                    flow: Down, spacing: 2.0,
                    det_title = <CheckText> {
                        width: Fill,
                        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 11.5 } }
                    }
                    det_category = <CheckMuted> {
                        width: Fill,
                        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
                    }
                }
            }
            det_desc = <CheckMuted> {
                width: Fill, height: Fit,
                draw_text: { wrap: Word, color: #c4c7cc, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
            }
            <CheckText> {
                width: Fill, height: Fit,
                draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.5 } }
                text: "Project structure"
            }
            <RoundedView> {
                width: Fill, height: Fit,
                padding: { left: 8.0, right: 8.0, top: 4.0, bottom: 4.0 },
                draw_bg: {
                    color: #101722
                    border_radius: 4.0
                    border_size: 1.0
                    border_color: #232f42
                }
                det_tree = <CheckMuted> {
                    width: Fill, height: Fit,
                    draw_text: { color: #c4c7cc, text_style: <THEME_FONT_CODE> { font_size: 8.0 } }
                }
            }
            <CheckText> {
                width: Fill, height: Fit,
                draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.5 } }
                text: "Template questions"
            }
            questions = <PortalList> {
                width: Fill, height: Fill,
                scroll_bar: <ScrollBar> {}
                QuestionRow = <QuestionRow> {}
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct CustomTemplatesView {
    #[deref]
    view: View,
    #[rust]
    rows: Vec<(String, String, String)>,
    #[rust]
    selected: Option<usize>,
    #[rust]
    questions: Vec<(String, String, String)>,
    #[rust]
    gallery: Vec<(String, String, String, bool)>,
}

impl Widget for CustomTemplatesView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if let CustomTemplatesAction::Install(_) = act {
            self.view
                .text_input(id!(install_row.install_box))
                .set_text(cx, "");
        }
        if act != CustomTemplatesAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let installed_list = self.view.portal_list(id!(list));
        let gallery_list = self.view.portal_list(id!(gallery));
        let questions_list = self.view.portal_list(id!(questions));
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = installed_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.rows.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((name, cat, desc)) = self.rows.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(CustomRow));
                    let picked = f64::from(u8::from(self.selected == Some(i)));
                    item.apply_over(cx, live! { draw_bg: { picked: (picked) } });
                    item.label(id!(name)).set_text(cx, name);
                    item.label(id!(category)).set_text(cx, cat);
                    item.label(id!(description)).set_text(cx, desc);
                    item.draw_all(cx, scope);
                }
            } else if let Some(mut list) = gallery_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.gallery.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((name, cat, desc, installed)) = self.gallery.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(GalleryRow));
                    item.label(id!(name)).set_text(cx, name);
                    item.label(id!(category)).set_text(cx, cat);
                    item.label(id!(description)).set_text(cx, desc);
                    let btn = item.button(id!(install));
                    btn.set_text(cx, if *installed { "Installed" } else { "Install" });
                    btn.set_enabled(cx, !*installed);
                    item.draw_all(cx, scope);
                }
            } else if let Some(mut list) = questions_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.questions.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((prompt, ans, hint)) = self.questions.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(QuestionRow));
                    item.label(id!(heading.prompt)).set_text(cx, prompt);
                    let inp = item.text_input(id!(answer));
                    if inp.text() != *ans {
                        inp.set_text(cx, ans);
                    }
                    item.label(id!(heading.hint)).set_text(cx, hint);
                    item.widget(id!(heading.hint))
                        .set_visible(cx, !hint.is_empty());
                    item.draw_all(cx, scope);
                }
            }
        }
        DrawStep::done()
    }
}

impl CustomTemplatesView {
    /// Updates the view from `(rows, selected, questions, gallery, refusal, detail)`.
    pub fn set_view(
        &mut self,
        cx: &mut Cx,
        (rows, selected, questions, gallery, refusal, (title, category, desc, tree)): CustomTemplatesParts,
    ) {
        self.rows = rows;
        self.selected = selected;
        self.questions = questions;
        self.gallery = gallery;
        self.view.label(id!(det_title)).set_text(cx, &title);
        self.view.label(id!(det_category)).set_text(cx, &category);
        self.view.label(id!(det_desc)).set_text(cx, &desc);
        self.view.label(id!(det_tree)).set_text(cx, &tree);
        self.view
            .label(id!(refusal))
            .set_text(cx, refusal.as_deref().unwrap_or(""));
        self.view.portal_list(id!(list)).redraw(cx);
        self.view.portal_list(id!(gallery)).redraw(cx);
        self.view.portal_list(id!(questions)).redraw(cx);
        self.redraw(cx);
    }

    /// Reads the user action emitted this frame, if any.
    pub fn action(&mut self, actions: &Actions) -> CustomTemplatesAction {
        if self
            .view
            .button(id!(installed_header.save_from_project))
            .clicked(actions)
        {
            return CustomTemplatesAction::SaveFromProject;
        }
        let typed = self.view.text_input(id!(install_row.install_box));
        let returned = typed.returned(actions).is_some();
        if self.view.button(id!(install_row.install)).clicked(actions) || returned {
            return CustomTemplatesAction::Install(typed.text());
        }
        if self
            .view
            .button(id!(gallery_header.refresh))
            .clicked(actions)
        {
            return CustomTemplatesAction::RefreshGallery;
        }
        for (i, item) in self.view.portal_list(id!(list)).items_with_actions(actions) {
            if item.button(id!(remove)).clicked(actions) {
                return CustomTemplatesAction::Remove(i);
            }
            if item.button(id!(hit)).clicked(actions) {
                return CustomTemplatesAction::Select(i);
            }
        }
        for (i, item) in self
            .view
            .portal_list(id!(gallery))
            .items_with_actions(actions)
        {
            if item.button(id!(install)).clicked(actions) {
                return CustomTemplatesAction::InstallFromGallery(i);
            }
        }
        for (i, item) in self
            .view
            .portal_list(id!(questions))
            .items_with_actions(actions)
        {
            if let Some(text) = item.text_input(id!(answer)).changed(actions) {
                return CustomTemplatesAction::Answer(i, text);
            }
        }
        CustomTemplatesAction::None
    }
}

impl CustomTemplatesViewRef {
    pub fn set_view(&self, cx: &mut Cx, parts: CustomTemplatesParts) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, parts);
        }
    }

    pub fn action(&self, actions: &Actions) -> CustomTemplatesAction {
        let own = actions
            .find_widget_action(self.widget_uid())
            .cast::<CustomTemplatesAction>();
        if own != CustomTemplatesAction::None {
            return own;
        }
        self.borrow_mut()
            .map_or(CustomTemplatesAction::None, |mut inner| {
                inner.action(actions)
            })
    }
}
