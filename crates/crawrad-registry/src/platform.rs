//! Platform families a project or component targets (`Desktop`, `Web`, `Mobile`).

/// A family of platforms a project's code can be built for.
///
/// Not a target triple: `Desktop` is Windows, Linux and macOS together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlatformFamily {
    /// Windows, Linux and macOS: a window on a desktop.
    Desktop,
    /// WebAssembly in a browser.
    Web,
    /// Android and iOS.
    Mobile,
}

impl PlatformFamily {
    /// Every platform family known to CrawRAD.
    pub const ALL: &'static [Self] = &[Self::Desktop, Self::Web, Self::Mobile];

    /// The word written in the manifest. Stable: it is persisted data.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_registry::PlatformFamily;
    /// assert_eq!(PlatformFamily::Desktop.key(), "desktop");
    /// assert_eq!(PlatformFamily::Web.key(), "web");
    /// assert_eq!(PlatformFamily::Mobile.key(), "mobile");
    /// ```
    pub const fn key(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Mobile => "mobile",
        }
    }

    /// What the IDE calls it on screen.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Web => "WebAssembly",
            Self::Mobile => "Mobile",
        }
    }

    /// Short label used in compact UI badges.
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Web => "Web",
            Self::Mobile => "Mobile",
        }
    }

    /// The manifest word back into a family. An unknown word is `None`, never
    /// a guess: a project written by a newer IDE must not be read as desktop.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_registry::PlatformFamily;
    /// assert_eq!(PlatformFamily::from_key("mobile"), Some(PlatformFamily::Mobile));
    /// assert_eq!(PlatformFamily::from_key("unknown"), None);
    /// ```
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|f| f.key() == key)
    }
}

/// The first of the `project`'s families the item is NOT available on, or
/// `None` when it is available on every one of them.
///
/// A project that builds for several families uses only what all of them
/// have: an event that a phone never fires, in an app that also runs on a
/// phone, is a bug waiting in the phone build (owner, 16/12/2026 -- what does
/// not apply is hidden or locked, never badged).
///
/// # Examples
///
/// ```
/// use crawrad_registry::{PlatformFamily, missing_family};
/// let both = [PlatformFamily::Desktop, PlatformFamily::Mobile];
/// assert_eq!(missing_family(|f| f != PlatformFamily::Mobile, &both), Some(PlatformFamily::Mobile));
/// assert_eq!(missing_family(|_| true, &both), None);
/// ```
pub fn missing_family(
    available_on: impl Fn(PlatformFamily) -> bool,
    project: &[PlatformFamily],
) -> Option<PlatformFamily> {
    project.iter().copied().find(|f| !available_on(*f))
}

impl PlatformFamily {
    /// Why an item is locked when this family lacks it, for a row's hint.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_registry::PlatformFamily;
    /// assert_eq!(PlatformFamily::Mobile.absence(), "not available on a phone");
    /// ```
    pub const fn absence(self) -> &'static str {
        match self {
            Self::Desktop => "not available on the desktop",
            Self::Web => "not available in a web page",
            Self::Mobile => "not available on a phone",
        }
    }
}

#[cfg(test)]
#[path = "test/platform/test.rs"]
mod test;
