use crate::{ComponentDesc, Events, ICON_SIZE, Props, component, non_visual_props};

/// **One field of a dataset** (#126), as the classic IDE's persistent field:
/// an item of the `Dataset`'s collection, kept in the form so the generator
/// can type `dataset.name` without asking the database. *Add all fields*
/// fills the collection from the table the dataset reads.
pub fn field() -> ComponentDesc {
    component!(
        "Field",
        display: "Field",
        base_name: "field",
        palette: "",
        prefix: "fld",
        size: (ICON_SIZE.0, ICON_SIZE.1),
        visual: false,
        emits_code: false,
        base: non_visual_props(),
        props: [
            Props::field(""),
            Props::data_type("text"),
            Props::required(false),
        ],
        events: [
            Events::FIELD_GET_TEXT,
            Events::FIELD_SET_TEXT,
            Events::FIELD_VALIDATE,
        ],
    )
}
