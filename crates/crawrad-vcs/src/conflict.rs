//! **Both sides of a conflict**, and the three ways out (#153).
//!
//! A merge that does not go through leaves the file on disk with the two
//! versions in it, between markers. Until something reads those markers, the
//! person is editing punctuation by hand and the IDE is watching.
//!
//! This reads them. [`Conflicted::parse`] takes the file and gives back its
//! regions: the text both sides agree on, and the clashes. [`Conflicted::take`]
//! gives the file back with a clash settled -- the three buttons every editor
//! puts over a conflict, as one function.
//!
//! # Nothing is lost and nothing is reflowed
//!
//! Every line is kept **with its ending**, and a region is raw text rather
//! than a list of lines. So a file with no conflict in it comes back byte for
//! byte, and a CRLF file settled here is still a CRLF file. A reader that
//! split on `\n` and joined on `\n` would quietly rewrite every line ending in
//! the repository the first time it touched a Windows checkout.
//!
//! # What counts as a marker
//!
//! **Exactly seven** of the character, then a space or the end of the line --
//! git's own rule. It matters more than it looks: a file that TALKS about
//! conflicts has lines starting with those characters, and this very crate's
//! tests are such a file. Eight is not a marker, and six is not either.
//!
//! # Two styles, because the person's config decides
//!
//! `merge.conflictStyle` is `merge` by default and gives two sides. Set to
//! `diff3` or `zdiff3` it adds what was there BEFORE, between `|||||||` and
//! `=======`. Both shapes were measured from a real conflicted merge; the base
//! is [`Option`] because the default style genuinely does not have one.

use crawrad_note::note;
#[note("conflict-conflicted")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conflicted {
    regions: Vec<Region>,
}

#[note("conflict-region")]
#[derive(Debug, Clone, PartialEq, Eq)]
enum Region {
    /// Text the merge agreed on, kept exactly as it is.
    Settled(String),
    /// Text the merge could not agree on, with the bytes git wrote for it:
    /// a clash the caller does not settle is put back exactly, and rebuilding
    /// the markers from the parts would lose the base section's own label.
    Clash { clash: Clash, written: String },
}

#[note("conflict-clash")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    /// What this side is called, after `<<<<<<<`. Usually `HEAD`.
    pub ours_label: String,
    /// What the other side is called, after `>>>>>>>`: a branch, a commit.
    pub theirs_label: String,
    /// The lines this side wants, with their endings.
    pub ours: String,
    /// The lines the other side wants, with their endings.
    pub theirs: String,
    /// What was there before both of them, when `merge.conflictStyle` keeps
    /// it. `None` under the default style, which genuinely does not have one.
    pub base: Option<String>,
    /// The line the `<<<<<<<` is on, one-based as the editor numbers them.
    pub start: usize,
    /// How many lines of the FILE the clash occupies, markers counted: what
    /// an editor needs to put its buttons over the right rows.
    pub lines: usize,
}

#[note("conflict-take")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Take {
    /// This branch's version.
    Ours,
    /// The incoming one's.
    Theirs,
    /// This branch's, then the incoming one's. The answer when both changes
    /// belong -- two functions added to the same place, say.
    Both,
}

impl Conflicted {
    #[note("conflict-conflicted-parse")]
    pub fn parse(text: &str) -> Conflicted {
        let mut reader = Reader::new(text);
        for line in text.split_inclusive('\n') {
            reader.read(line);
        }
        Conflicted {
            regions: reader.finish(),
        }
    }

    #[note("conflict-conflicted-clashes")]
    pub fn clashes(&self) -> Vec<&Clash> {
        self.regions
            .iter()
            .filter_map(|region| match region {
                Region::Clash { clash, .. } => Some(clash),
                Region::Settled(_) => None,
            })
            .collect()
    }

    #[note("conflict-conflicted-is-conflicted")]
    pub fn is_conflicted(&self) -> bool {
        self.regions
            .iter()
            .any(|region| matches!(region, Region::Clash { .. }))
    }

    #[note("conflict-conflicted-take")]
    pub fn take(&self, which: usize, take: Take) -> String {
        self.rebuild(|index| (index == which).then_some(take))
    }

    #[note("conflict-conflicted-take-all")]
    pub fn take_all(&self, take: Take) -> String {
        self.rebuild(|_| Some(take))
    }

    #[note("conflict-conflicted-rebuild")]
    fn rebuild(&self, mut decide: impl FnMut(usize) -> Option<Take>) -> String {
        let mut out = String::new();
        let mut index = 0;
        for region in &self.regions {
            match region {
                Region::Settled(text) => out.push_str(text),
                Region::Clash { clash, written } => {
                    match decide(index) {
                        Some(Take::Ours) => out.push_str(&clash.ours),
                        Some(Take::Theirs) => out.push_str(&clash.theirs),
                        Some(Take::Both) => {
                            // No separator is added between them. A side's
                            // last line always carries its ending: a marker
                            // line follows it, so it is never the last line
                            // of the file. A guard for that case would be a
                            // guard no input can reach.
                            out.push_str(&clash.ours);
                            out.push_str(&clash.theirs);
                        }
                        None => out.push_str(written),
                    }
                    index += 1;
                }
            }
        }
        out
    }
}

#[note("conflict-inside")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inside {
    Settled,
    Ours,
    Base,
    Theirs,
}

#[note("conflict-reader")]
struct Reader<'a> {
    text: &'a str,
    regions: Vec<Region>,
    inside: Inside,
    settled: String,
    ours: String,
    base: String,
    theirs: String,
    ours_label: String,
    /// Whether this clash carried a `|||||||` section. The BUFFER cannot
    /// answer that: `diff3` writes an EMPTY base when both sides added lines,
    /// and that is still a base.
    saw_base: bool,
    /// Where the `<<<<<<<` of the clash being read is, in bytes and in lines.
    clash_at: (usize, usize),
    offset: usize,
    line: usize,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Reader<'a> {
        Reader {
            text,
            regions: Vec::new(),
            inside: Inside::Settled,
            settled: String::new(),
            ours: String::new(),
            base: String::new(),
            theirs: String::new(),
            ours_label: String::new(),
            saw_base: false,
            clash_at: (0, 0),
            offset: 0,
            line: 1,
        }
    }

    fn read(&mut self, raw: &str) {
        match self.inside {
            Inside::Settled => self.in_settled(raw),
            Inside::Ours => self.in_ours(raw),
            Inside::Base => self.in_base(raw),
            Inside::Theirs => self.in_theirs(raw),
        }
        self.offset += raw.len();
        self.line += 1;
    }

    fn in_settled(&mut self, raw: &str) {
        match marker(raw, b'<') {
            Some(label) => {
                if !self.settled.is_empty() {
                    self.regions
                        .push(Region::Settled(std::mem::take(&mut self.settled)));
                }
                self.ours_label = label.to_string();
                self.saw_base = false;
                self.clash_at = (self.offset, self.line);
                self.inside = Inside::Ours;
            }
            None => self.settled.push_str(raw),
        }
    }

    fn in_ours(&mut self, raw: &str) {
        if marker(raw, b'|').is_some() {
            self.saw_base = true;
            self.inside = Inside::Base;
        } else if marker(raw, b'=').is_some() {
            self.inside = Inside::Theirs;
        } else {
            self.ours.push_str(raw);
        }
    }

    fn in_base(&mut self, raw: &str) {
        match marker(raw, b'=') {
            Some(_) => self.inside = Inside::Theirs,
            None => self.base.push_str(raw),
        }
    }

    fn in_theirs(&mut self, raw: &str) {
        let Some(label) = marker(raw, b'>') else {
            self.theirs.push_str(raw);
            return;
        };
        let written = self.text[self.clash_at.0..self.offset + raw.len()].to_string();
        let clash = Clash {
            ours_label: std::mem::take(&mut self.ours_label),
            theirs_label: label.to_string(),
            ours: std::mem::take(&mut self.ours),
            theirs: std::mem::take(&mut self.theirs),
            base: self.saw_base.then(|| std::mem::take(&mut self.base)),
            start: self.clash_at.1,
            lines: self.line + 1 - self.clash_at.1,
        };
        self.regions.push(Region::Clash { clash, written });
        self.base.clear();
        self.saw_base = false;
        self.inside = Inside::Settled;
    }

    fn finish(mut self) -> Vec<Region> {
        // A clash with no `>>>>>>>` is not a clash: the file is whatever it
        // is, and losing the person's bytes to a guess is worse than showing
        // them markers.
        if self.inside != Inside::Settled {
            self.settled.push_str(&self.text[self.clash_at.0..]);
        }
        if !self.settled.is_empty() {
            self.regions.push(Region::Settled(self.settled));
        }
        self.regions
    }
}

#[note("conflict-marker")]
fn marker(line: &str, ch: u8) -> Option<&str> {
    let body = line.trim_end_matches(['\n', '\r']);
    let (head, rest) = body.split_at_checked(7)?;
    if head.bytes().any(|byte| byte != ch) {
        return None;
    }
    match rest.strip_prefix(' ') {
        Some(label) => Some(label),
        None if rest.is_empty() => Some(""),
        None => None,
    }
}

#[cfg(test)]
#[path = "test/conflict/test.rs"]
mod test;
