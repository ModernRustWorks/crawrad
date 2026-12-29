//! What floats over an editor: the suggestions, the hover card, the parameters.
//!
//! The marks of the gutter are drawn some depth above the text, so a list that
//! only comes after them was crossed by the ones it covered. What is inside this
//! layer is drawn above every one of them.

use makepad_widgets::*;

/// Above the deepest thing an editor draws.
const LIFT: f32 = 6.0;

live_design! {
    use link::widgets::*;

    pub FloatingLayer = {{FloatingLayer}} {
        width: Fill, height: Fill,
        flow: Overlay,
    }
}

/// A `View` whose content is drawn above the editor it covers.
#[derive(Live, LiveHook, Widget)]
pub struct FloatingLayer {
    #[deref]
    view: View,
    #[rust]
    list: Option<DrawList2d>,
}

impl Widget for FloatingLayer {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let list = self.list.get_or_insert_with(|| DrawList2d::new(cx));
        list.begin_always(cx);
        self.view.draw_walk_all(cx, scope, walk);
        list.end(cx);
        list.set_view_transform(cx, &Mat4::translation(vec3(0.0, 0.0, LIFT)));
        DrawStep::done()
    }
}
