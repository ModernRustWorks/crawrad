use crate::{ComponentDesc, Events, Props, TextLine, component};

pub fn edit() -> ComponentDesc {
    let mut d = component!(
        "Edit",
        display: "Edit",
        base_name: "edit",
        palette: "Standard",
        prefix: "edt",
        size: (200.0, 24.0),
        text: TextLine::Centered,
        provides: [crate::OWN_FACE],
        props: [
            Props::text("").bindable().runtime_state(),
            Props::password_char(""),
            Props::readonly(false),
            Props::text_hint(""),
            Props::makepad_text_label(""),
            Props::makepad_text_margin(),
            Props::numbers_only(false),
            Props::keyboard(),
            Props::max_length(0),
            Props::alignment("taLeftJustify"),
            Props::char_case("ecNormal"),
        ],
        events: [
            Events::CHANGE,
            Events::ENTER,
            Events::EXIT,
            Events::KEY_DOWN,
            Events::KEY_UP,
            Events::KEY_PRESS,
            Events::RETURN,
        ],
    );
    // Font, Color, ParentFont, ParentColor
    d.props.extend(crate::components::base::appearance_props());
    d
}
