use crate::{ComponentDesc, Events, Props, TextLine, component};
use crawrad_note::note;

#[note("components-date-time-picker-date-time-picker")]
pub fn date_time_picker() -> ComponentDesc {
    let mut d = component!(
        "DateTimePicker",
        display: "DateTimePicker",
        base_name: "date_time_picker",
        palette: "Win32",
        prefix: "dtp",
        size: (140.0, 24.0),
        text: TextLine::Centered,
        provides: [crate::OWN_FACE],
        props: [
            Props::readonly(false),
            Props::date_time_picker_kind("dtkDate"),
            Props::date_time_value("2000-01-01").bindable(),
            Props::min_date(""),
            Props::max_date(""),
            Props::slint_border_radius(4),
            // The floating label hangs on the field's FRAME (#184), so every
            // boxed field offers it -- as `InputDecoration` does in Flutter.
            Props::makepad_text_label(""),
            Props::makepad_text_margin(),
        ],
        events: [
            Events::CHANGE,
            Events::ENTER,
            Events::EXIT,
        ],
    );
    d.props.extend(crate::components::base::appearance_props());
    d
}
