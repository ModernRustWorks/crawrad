//! **The lanes of the history graph** (#153): which column each commit sits
//! in, where a branch opens and where a merge closes.
//!
//! A [`Row`] is the drawing of one commit, in lanes: what crosses its top
//! half, what crosses its bottom half, where the dot is, and which lanes the
//! dot is joined to across the middle. Drawn with lines and a dot by the
//! panel; [`Row::sketch`] writes the same row as characters, for tests and
//! for an agent reading the panel.
//!
//! The commits must come in an order where no parent is listed before all
//! its children -- what `git log --date-order` guarantees -- or a lane would
//! wait for a commit that was already drawn.

/// One commit as the graph needs it: its hash and its parents' hashes.
pub type Node = (String, Vec<String>);

/// One commit's row of the graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// How many lanes the row is drawn across.
    pub width: usize,
    /// The lane of the commit's dot.
    pub node: usize,
    /// Lanes with a line in the top half: they come from the commits above.
    pub up: Vec<usize>,
    /// Lanes with a line in the bottom half: they go on to the commits below.
    pub down: Vec<usize>,
    /// Lanes joined to the dot across the middle: a merged branch ending
    /// here, or a merge's second parent starting here.
    pub joins: Vec<usize>,
}

impl Row {
    /// The row as two lines of characters: the commit's, then the one under
    /// it -- the shape `git log --graph` prints, one lane two characters wide.
    pub fn sketch(&self) -> (String, String) {
        let mut top = vec![' '; self.width * 2];
        let mut under = vec![' '; self.width * 2];
        for &c in &self.down {
            under[c * 2] = '│';
        }
        for c in 0..self.width {
            let (up, down) = (self.up.contains(&c), self.down.contains(&c));
            top[c * 2] = match (c == self.node, up, down) {
                (true, ..) => '●',
                (false, true, true) => '│',
                (false, true, false) if c > self.node => '╯',
                (false, true, false) => '╰',
                (false, false, true) if c > self.node => '╮',
                (false, false, true) => '╭',
                _ => ' ',
            };
        }
        for &j in &self.joins {
            let (a, b) = (self.node.min(j), self.node.max(j));
            for cell in &mut top[a * 2 + 1..b * 2] {
                *cell = match *cell {
                    ' ' => '─',
                    '│' => '┼',
                    '╯' | '╰' => '┴',
                    '╮' | '╭' => '┬',
                    other => other,
                };
            }
        }
        let text = |v: Vec<char>| v.into_iter().collect::<String>().trim_end().to_string();
        (text(top), text(under))
    }
}

/// Lays out the lanes of `nodes`, one [`Row`] per node, in the same order.
pub fn rows(nodes: &[Node]) -> Vec<Row> {
    let mut lanes: Vec<Option<String>> = Vec::new();
    let mut out = Vec::with_capacity(nodes.len());
    for (hash, parents) in nodes {
        let col = match waiting(&lanes, hash) {
            Some(c) => c,
            None => free(&mut lanes),
        };
        let up: Vec<usize> = (0..lanes.len()).filter(|&c| lanes[c].is_some()).collect();
        // Other lanes that waited for this same commit end here: branches
        // merged into it, joined to its dot.
        let mut joins: Vec<usize> = (0..lanes.len())
            .filter(|&c| c != col && lanes[c].as_deref() == Some(hash.as_str()))
            .collect();
        for &c in &joins {
            lanes[c] = None;
        }
        lanes[col] = parents.first().cloned();
        // A second parent opens a lane of its own, unless one already waits
        // for that commit -- then the stroke joins that one.
        for parent in parents.iter().skip(1) {
            let c = match waiting(&lanes, parent) {
                Some(c) => c,
                None => {
                    let c = free(&mut lanes);
                    lanes[c] = Some(parent.clone());
                    c
                }
            };
            if !joins.contains(&c) {
                joins.push(c);
            }
        }
        let down: Vec<usize> = (0..lanes.len()).filter(|&c| lanes[c].is_some()).collect();
        let width = lanes.len().max(col + 1);
        out.push(Row {
            width,
            node: col,
            up,
            down,
            joins,
        });
    }
    out
}

fn waiting(lanes: &[Option<String>], hash: &str) -> Option<usize> {
    lanes.iter().position(|l| l.as_deref() == Some(hash))
}

/// The first lane nobody waits for, or a new one at the right.
fn free(lanes: &mut Vec<Option<String>>) -> usize {
    match lanes.iter().position(Option::is_none) {
        Some(c) => c,
        None => {
            lanes.push(None);
            lanes.len() - 1
        }
    }
}

#[cfg(test)]
#[path = "test/graph/test.rs"]
mod tests;
