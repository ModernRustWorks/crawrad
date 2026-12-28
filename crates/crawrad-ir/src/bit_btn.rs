//! The caption and the result a `BitBtn` gets from its `Kind`, for the designer and the
//! generators alike.

/// The caption and the `ModalResult` that come with each `Kind` of a `BitBtn`.
///
/// `None` for `bkCustom`, which brings neither.
///
/// # Examples
///
/// ```rust
/// assert_eq!(crawrad_ir::bit_btn::standard("bkYes"), Some(("Yes", "mrYes")));
/// assert_eq!(crawrad_ir::bit_btn::standard("bkCustom"), None);
/// ```
pub fn standard(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "bkOK" => ("OK", "mrOk"),
        "bkCancel" => ("Cancel", "mrCancel"),
        "bkHelp" => ("Help", "mrNone"),
        "bkClose" => ("Close", "mrClose"),
        "bkYes" => ("Yes", "mrYes"),
        "bkNo" => ("No", "mrNo"),
        _ => return None,
    })
}

/// The caption a `BitBtn` of this `kind` shows instead of its own `text`.
///
/// `None` when it shows its own: the kind brings no caption, or somebody wrote one. A
/// text equal to the class or to the control's `name` is the one it was born with.
///
/// # Examples
///
/// ```rust
/// use crawrad_ir::bit_btn::kind_caption;
/// assert_eq!(kind_caption("bkOK", "", "btn_go"), Some("OK"));
/// assert_eq!(kind_caption("bkClose", "btn_go", "btn_go"), Some("Close"));
/// assert_eq!(kind_caption("bkOK", "Send", "btn_go"), None);
/// assert_eq!(kind_caption("bkCustom", "", "btn_go"), None);
/// ```
pub fn kind_caption(kind: &str, text: &str, name: &str) -> Option<&'static str> {
    let untouched = text.is_empty() || text == "BitBtn" || text == name;
    standard(kind)
        .filter(|_| untouched)
        .map(|(caption, _)| caption)
}
