//! `CrawradScrollBars` off Android: makepad's own bars. One `live_design!`
//! per file: makepad registers the DSL by file and refuses a second one.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;

    pub CrawradScrollBars = <ScrollBars> {}
}
