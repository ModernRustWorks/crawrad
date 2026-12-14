use crate::{Line, char::CharExt, layout::InlineElement, str::StrExt};

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct WrapData {
    pub wraps: Vec<usize>,
    pub indent_column_count: usize,
}

pub fn compute_wrap_data(line: Line<'_>, wrap_column: usize) -> WrapData {
    let indent_column_count: usize = line
        .text
        .indent()
        .unwrap_or("")
        .chars()
        .map(|char| char.column_count())
        .sum();
    let mut byte_index = 0;
    let mut column_index = 0;
    let mut wraps = Vec::new();
    // How much of the line's OWN text has been laid out. Text written after
    // the end of the line -- the debugger's values, the caret line's blame --
    // never opens a wrap: a wrapped note pushed the code under it down a
    // row, measured on the running IDE (#153). It runs past the edge and is
    // cut there instead, as in other editors.
    let mut own = 0;
    for element in line.inline_elements() {
        match element {
            InlineElement::Text { text, is_inlay } => {
                let after_the_line = is_inlay && own >= line.text.len();
                if !is_inlay {
                    own += text.len();
                }
                for string in text.split_whitespace_boundaries() {
                    let column_count: usize = string.chars().map(|char| char.column_count()).sum();
                    if !after_the_line && column_index + column_count > wrap_column {
                        column_index = indent_column_count;
                        wraps.push(byte_index);
                    }
                    column_index += column_count;
                    byte_index += string.len();
                }
            }
            InlineElement::Widget(widget) => {
                if column_index + widget.column_count > wrap_column {
                    column_index = indent_column_count;
                    wraps.push(byte_index);
                }
                column_index += widget.column_count;
                byte_index += 1;
            }
        }
    }
    WrapData {
        wraps,
        indent_column_count,
    }
}
