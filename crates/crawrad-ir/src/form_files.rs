//! The files a form is made of.

use std::path::{Path, PathBuf};

/// The files on disk of the form at `form`, itself first: what the generator writes for
/// it, the code of its handlers, and the folder of the modules of that code. Of any other
/// file, only itself.
pub fn form_files(form: &Path) -> Vec<PathBuf> {
    let mut files = vec![form.to_path_buf()];
    if form.extension().is_none_or(|e| e != "crawform") {
        return files;
    }
    let code = form.with_extension("rs");
    files.push(form.with_extension("designer.rs"));
    // Without the form's own `.rs`, a folder of the same name is somebody else's
    if code.is_file() {
        files.push(form.with_extension(""));
    }
    files.push(code);
    files.retain(|file| file == form || file.exists());
    files
}

#[cfg(test)]
#[path = "test/form_files/test.rs"]
mod tests;
