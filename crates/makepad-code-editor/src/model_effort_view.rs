//! **Which agent, which model, how hard it thinks** -- one dialog body.
//!
//! Three [`ComboView`]s and an OK. It knows nothing about ACP: a screen
//! hands it three lists and it says which item was taken, so the deciding
//! stays with `crawrad-agent` and the drawing stays here.
//!
//! [`ComboView`]: crate::combo_view::ComboView

use crate::combo_view::{ComboAction, ComboViewRef, ComboViewWidgetRefExt};
use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;
    use crate::combo_view::*;

    pub ModelEffortView = {{ModelEffortView}} {
        width: Fill, height: Fit, flow: Down, spacing: 8.0,

        <Label> {
            draw_text: { color: #8b8b90, text_style: { font_size: 9.5 } }
            text: "ACP agent"
        }
        me_agent = <ComboView> {}

        me_model_label = <Label> {
            draw_text: { color: #8b8b90, text_style: { font_size: 9.5 } }
            text: "Model"
        }
        me_model = <ComboView> {}

        me_effort_box = <View> {
            width: Fill, height: Fit, flow: Down, spacing: 4.0,
            <Label> {
                draw_text: { color: #8b8b90, text_style: { font_size: 9.5 } }
                text: "Effort"
            }
            me_effort = <ComboView> {}
        }
    }
}

/// The three combos, in the order the dialog shows them.
pub const COMBOS: [&[LiveId]; 3] = [id!(me_agent), id!(me_model), id!(me_effort)];

/// **Which of the three lists a control name is**, or `None`.
///
/// `dialog.set_field` arrives with a name and nothing else, and the screen
/// needs to know whether the agent, the model or the level just changed.
///
/// # Examples
///
pub fn place_of_combo(name: LiveId) -> Option<usize> {
    COMBOS.iter().position(|c| c[0] == name)
}

/// **What the reader took, and from which list.**
#[derive(Clone, Debug, DefaultNone)]
pub enum ModelEffortAction {
    /// The item at this place, in the list at this place in [`COMBOS`].
    Took {
        list: usize,
        at: usize,
    },
    None,
}

#[derive(Live, Widget)]
pub struct ModelEffortView {
    #[deref]
    view: View,
}

impl LiveHook for ModelEffortView {}

impl Widget for ModelEffortView {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

impl ModelEffortView {
    /// A combo of this body, by its place in [`COMBOS`].
    fn combo(&self, nth: usize) -> ComboViewRef {
        self.view.widget(COMBOS[nth]).as_combo_view()
    }

    /// **Shows the three lists**, naming the agent whose models these are.
    ///
    /// A list with nothing in it takes its row off the screen rather than
    /// drawing an empty control, which reads as broken.
    pub fn set_offers(
        &mut self,
        cx: &mut Cx,
        who: &str,
        offers: [(Vec<String>, Option<usize>); 3],
    ) {
        self.view
            .label(id!(me_model_label))
            .set_text(cx, &format!("Model ({who})"));
        self.view
            .view(id!(me_effort_box))
            .set_visible(cx, !offers[2].0.is_empty());
        for (nth, (labels, at)) in offers.into_iter().enumerate() {
            self.combo(nth).set_items(cx, labels, at);
        }
    }

    /// **Answers a click.** Opening one list shuts the other two: two over
    /// each other and the reader loses track of which is which.
    pub fn action(&mut self, cx: &mut Cx, actions: &Actions) -> ModelEffortAction {
        for list in 0..COMBOS.len() {
            match self.combo(list).action(cx, actions) {
                ComboAction::Turned => {
                    for other in 0..COMBOS.len() {
                        if other != list {
                            self.combo(other).shut(cx);
                        }
                    }
                    return ModelEffortAction::None;
                }
                ComboAction::Pick(at) => return ModelEffortAction::Took { list, at },
                ComboAction::None => {}
            }
        }
        ModelEffortAction::None
    }
}

impl ModelEffortViewRef {
    /// [`ModelEffortView::set_offers`], through the reference.
    pub fn set_offers(&self, cx: &mut Cx, who: &str, offers: [(Vec<String>, Option<usize>); 3]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_offers(cx, who, offers);
        }
    }

    /// [`ModelEffortView::action`], through the reference.
    pub fn action(&self, cx: &mut Cx, actions: &Actions) -> ModelEffortAction {
        match self.borrow_mut() {
            Some(mut inner) => inner.action(cx, actions),
            None => ModelEffortAction::None,
        }
    }
}
