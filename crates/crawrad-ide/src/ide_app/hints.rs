//! Hints: what the mouse rests on says its name, or why it cannot be used.

use super::*;
use crawrad_project::hints;
use crawrad_runtime_makepad::hint_place::{hint_at, named_at, row_at};

impl IdeApp {
    /// Shows the hint of what is under `at`, or takes away the one on the screen.
    pub(super) fn follow_hint(&mut self, cx: &mut Cx, at: DVec2) {
        let said = if self.open_menu.is_some() {
            self.menu_row_hint(cx, at)
        } else if self.open_veil().is_some() {
            None
        } else {
            let here = self.badge_hint(at).or_else(|| self.icon_hint(cx, at));
            here.or_else(|| self.toolbox_hint(cx, at))
        };
        if said == self.hint {
            return;
        }
        self.drop_hint(cx);
        if let Some(text) = &said {
            let window = self.ui.area().rect(cx).size;
            let tip = self.ui.tooltip(id!(ide_tooltip));
            tip.show_with_options(cx, hint_at(at, window, text), text);
        }
        self.hint = said;
    }

    pub(super) fn drop_hint(&mut self, cx: &mut Cx) {
        if self.hint.take().is_some() {
            self.ui.tooltip(id!(ide_tooltip)).hide(cx);
        }
    }

    /// The name of an icon that has no text of its own, and its shortcut.
    fn icon_hint(&self, cx: &Cx, at: DVec2) -> Option<String> {
        if let Some(panel) = self.painel_do_trilho_em(at) {
            return Some(panel.label().to_string());
        }
        let mut commands = toolbar::Command::ALL.iter();
        let on = |w: WidgetRef| w.visible() && w.area().rect(cx).contains(at);
        if let Some(c) = commands.find(|c| on(self.bar_widget(**c, live_id!(button)))) {
            return hints::of_command(*c, self.esquema_teclado);
        }
        let said = named_at(cx, &self.ui, hints::WINDOW, at).or_else(|| {
            let shown = self.painel_no_corpo_em(cx, &self.arranjo(), at)?;
            let panel = self.painel(shown);
            let snap = [("btn_designer_snap", crawrad_designer::SNAP_HINT)];
            let row = row_at(cx, &panel.portal_list(id!(explorer_body.explorer_list)), at);
            let row = row.filter(|_| shown == Panel::Explorer);
            row.and_then(|(_, row)| named_at(cx, &row, hints::EXPLORER_ROW, at))
                .or_else(|| named_at(cx, &panel, hints::of_panel(shown), at))
                .or_else(|| named_at(cx, &panel, &snap, at))
        });
        said.map(str::to_string)
    }

    /// The base of the inherited component whose badge is there.
    fn badge_hint(&self, at: DVec2) -> Option<String> {
        if self.host.center().is_text() {
            return None;
        }
        self.canvas()
            .borrow::<DesignCanvas>()?
            .inherited_badge_at(at)?;
        let base = self.host.doc()?.ir().inherits()?.to_string();
        Some(format!("Inherited from {base}"))
    }

    /// Why the greyed row of the Toolbox under the mouse is grey.
    fn toolbox_hint(&self, cx: &Cx, at: DVec2) -> Option<String> {
        let panel = self.painel(Panel::Components);
        let list = panel.portal_list(id!(toolbox_palette.toolbox_list));
        let (row, _) = row_at(cx, &list, at)?;
        self.linhas_da_paleta().get(row)?.hint()
    }

    /// Why the greyed row of the open menu under the mouse is grey.
    fn menu_row_hint(&self, cx: &Cx, at: DVec2) -> Option<String> {
        let over = |panel: &[LiveId], rows: Vec<menu::Row>| {
            let rect = self.ui.widget(panel).area().rect(cx);
            let y = at.y - rect.pos.y - MENU_PADDING;
            let i = rect
                .contains(at)
                .then(|| menu::row_at(&rows, y, MENU_ROW_HEIGHT, MENU_SEPARATOR_HEIGHT))??;
            let row = rows.get(i).filter(|row| !row.enabled && !row.separator)?;
            self.refusal(row.action.as_deref()?, &row.args)
        };
        let sub = self.open_submenu.is_some();
        let sub = sub
            .then(|| over(id!(menu_sub_popup), self.submenu_rows()))
            .flatten();
        sub.or_else(|| over(id!(menu_popup), self.menu_rows()))
    }
}
