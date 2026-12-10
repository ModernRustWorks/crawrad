//! **What the IDE says about itself**, as plain rows.
//!
//! Pure: no window, no probing, and nothing that can fail. The Environment
//! Check already asks the machine what toolchain it has, and asks it slowly
//! -- this says only what the build itself knows, so the box opens at once.

use crawrad_note::note;

/// **One line of the About box**: what it is, and what it says.
#[note("about-fact")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    /// The name on the left, empty for a line that stands alone.
    pub name: String,
    /// What it says, on the right.
    pub said: String,
}

/// **What the IDE is**, as the About box shows it.
///
/// Every value comes from the caller, which is the shipped binary: it reads
/// its OWN manifest. A crate that read its own would answer for itself and
/// not for the IDE, which is the mistake the splash already refuses to make.
#[note("about-product")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct About {
    /// The full version, all three numbers: this is where a bug report reads it.
    pub version: &'static str,
    pub authors: &'static str,
    pub license: &'static str,
    pub home: &'static str,
    /// The Rust edition the IDE is built to.
    pub edition: &'static str,
}

impl About {
    /// **The heading**, which is the product and its full version.
    #[note("about-heading")]
    pub fn heading(&self) -> String {
        match self.version.trim() {
            "" => "CrawRAD".to_string(),
            version => format!("CrawRAD {version}"),
        }
    }

    /// **The rows**, in the order they are read.
    ///
    /// A value that is empty leaves its row out rather than showing a name
    /// with nothing beside it: a blank in an About box reads as a defect.
    #[note("about-facts")]
    pub fn facts(&self) -> Vec<Fact> {
        let authors = self
            .authors
            .split(':')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
        // The © belongs to the name, not to the row: with no author it would
        // have left "© " behind, which passes an is-it-empty test and reads
        // as a defect on screen. My own test caught it.
        let copyright = match authors.is_empty() {
            true => String::new(),
            false => format!("© {authors}"),
        };
        [
            ("Copyright", copyright),
            ("License", self.license.trim().to_string()),
            ("Home", self.home.trim().to_string()),
            ("Rust edition", self.edition.trim().to_string()),
            ("Platform", platform),
        ]
        .into_iter()
        .filter(|(_, said)| !said.trim().is_empty())
        .map(|(name, said)| Fact {
            name: name.to_string(),
            said,
        })
        .collect()
    }
}

impl About {
    /// **The rows as a view takes them**: a name and what it says.
    ///
    /// The shell was reshaping [`About::facts`] itself, which put a `map` in
    /// the one crate whose every line is rationed. A view wants pairs; this
    /// gives pairs.
    #[note("about-rows")]
    pub fn rows(&self) -> Vec<(String, String)> {
        self.facts().into_iter().map(|f| (f.name, f.said)).collect()
    }
}

#[cfg(test)]
#[path = "test/about/test.rs"]
mod test;
