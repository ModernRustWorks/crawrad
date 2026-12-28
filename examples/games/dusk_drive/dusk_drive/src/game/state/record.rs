//! The best result, kept from one day to another in the folder of the user.

use std::path::{Path, PathBuf};

/// Where it is kept; nowhere in a web page, or on a system that does not say.
pub fn place() -> Option<PathBuf> {
    let folder = ["APPDATA", "XDG_DATA_HOME", "HOME"]
        .iter()
        .find_map(std::env::var_os)?;
    Some(Path::new(&folder).join("Dusk Drive").join("best.txt"))
}

/// The best there is: zero when nobody arrived yet, or the file is not of numbers.
pub fn read(place: &Path) -> u64 {
    std::fs::read_to_string(place)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Keeps `points`. A game that cannot keep it is played all the same.
pub fn keep(place: &Path, points: u64) {
    if let Some(folder) = place.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(place, points.to_string());
}

#[cfg(test)]
#[path = "../../test/record/test.rs"]
mod tests;
