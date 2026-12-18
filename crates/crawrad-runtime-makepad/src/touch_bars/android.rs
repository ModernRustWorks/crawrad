//! `CrawradScrollBars` on Android: the bars take no room and draw nothing,
//! a finger scrolls the content (see `touch_scroll`). One `live_design!` per
//! file: makepad registers the DSL by file and refuses a second one.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;

    pub CrawradScrollBars = <ScrollBars> {
        scroll_bar_x: { bar_size: 0.0, draw_bg: { size: 0.0 } }
        scroll_bar_y: { bar_size: 0.0, draw_bg: { size: 0.0 } }
    }
}
