//! The `[lints]` table of a `Cargo.toml`, as something to read and change.
//!
//! One page of lint settings that `cargo` and CI both obey, which is the
//! first thing #167 asks for. The table is the ONLY place that gives that:
//! a setting kept anywhere else is a setting the build does not see.

use crawrad_note::note;
#[note("lints-level")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Say nothing.
    Allow,
    /// Say it and carry on.
    Warn,
    /// Fail the build.
    Deny,
    /// Fail the build, and nothing further down may allow it again.
    Forbid,
}

impl Level {
    /// The word to write in the manifest.
    pub fn written(self) -> &'static str {
        match self {
            Level::Allow => "allow",
            Level::Warn => "warn",
            Level::Deny => "deny",
            Level::Forbid => "forbid",
        }
    }

    /// The level a word names, or `None` when `cargo` would not take it.
    pub fn of_word(word: &str) -> Option<Level> {
        match word {
            "allow" => Some(Level::Allow),
            "warn" => Some(Level::Warn),
            "deny" => Some(Level::Deny),
            "forbid" => Some(Level::Forbid),
            _ => None,
        }
    }
}

/// **One lint**, as the manifest sets it.
///
/// `priority` orders what reaches the compiler: a lower number is passed
/// EARLIER, so a group set to `-1` is overridden by a specific lint left at
/// `0`. That is how `clippy::all = "deny"` lives beside one lint allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lint {
    /// `rust`, `clippy`, `rustdoc`, or whatever tool the team added.
    pub tool: String,
    /// The lint's own name, without the tool in front.
    pub name: String,
    /// How loud it is.
    pub level: Level,
    /// Where it sits in the order; 0 unless the manifest says otherwise.
    pub priority: i64,
}

#[note("lints-lints")]
#[derive(Debug, Clone)]
pub struct Lints {
    doc: toml_edit::DocumentMut,
}

impl Lints {
    /// Reads a manifest.
    ///
    /// # Errors
    ///
    /// A phrase for the panel: the file is not TOML.
    pub fn of_manifest(text: &str) -> Result<Lints, String> {
        match text.parse::<toml_edit::DocumentMut>() {
            Ok(doc) => Ok(Lints { doc }),
            Err(said) => Err(format!("Cargo.toml could not be read: {said}")),
        }
    }

    /// **Whether the lints come from the workspace** instead of from here.
    ///
    /// `lints.workspace = true` and a tool table CANNOT both be in one
    /// manifest -- cargo refuses the file outright. So this is the question
    /// to ask before offering to change anything.
    pub fn inherits_the_workspace(&self) -> bool {
        self.doc
            .get("lints")
            .and_then(|lints| lints.get("workspace"))
            .and_then(toml_edit::Item::as_bool)
            .unwrap_or(false)
    }

    /// **Every lint the manifest sets**, tool by tool.
    ///
    /// In the manifest's own order, because a person reading the page beside
    /// the file should find the same thing in the same place.
    pub fn listed(&self) -> Vec<Lint> {
        let mut found = Vec::new();
        let Some(lints) = self
            .doc
            .get("lints")
            .and_then(toml_edit::Item::as_table_like)
        else {
            return found;
        };
        for (tool, table) in lints.iter() {
            // `workspace = true` is not a tool.
            let Some(table) = table.as_table_like() else {
                continue;
            };
            for (name, setting) in table.iter() {
                if let Some(lint) = read_setting(tool, name, setting) {
                    found.push(lint);
                }
            }
        }
        found
    }

    /// **Sets one lint's level**, adding it when it is not there yet.
    ///
    /// `priority` of `None` LEAVES an existing priority alone and writes the
    /// short form for a new lint. Dropping a priority the person set would
    /// quietly reorder what the compiler is told, from a page that only
    /// offered to change the level.
    ///
    /// A priority of `Some(0)` is also written short: 0 is the default, so
    /// writing it down says nothing cargo does not already assume.
    ///
    /// # Errors
    ///
    /// The manifest takes its lints from the workspace. The message says what
    /// to do about it, because the alternative -- writing the lint anyway --
    /// produces a file cargo refuses to parse at all.
    pub fn set(
        &mut self,
        tool: &str,
        name: &str,
        level: Level,
        priority: Option<i64>,
    ) -> Result<(), String> {
        if self.inherits_the_workspace() {
            return Err(format!(
                "this Cargo.toml takes its lints from the workspace, so `{tool}::{name}` \
                 belongs in the workspace's own [workspace.lints.{tool}]. To set it here \
                 instead, remove `workspace = true` from [lints] first -- cargo refuses a \
                 manifest that has both."
            ));
        }

        let was = self.priority_of(tool, name);
        let keeping = match priority {
            Some(given) => given,
            None => was.unwrap_or(0),
        };

        let lints = self
            .doc
            .entry("lints")
            .or_insert_with(implicit_table)
            .as_table_mut()
            .ok_or_else(|| "[lints] is in the manifest but is not a table".to_string())?;
        // No `set_implicit` here. `implicit_table` makes the one this adds
        // implicit, and forcing it on a table that is ALREADY there would
        // delete a `[lints]` header the person wrote. The test below holds
        // that; nothing held it before, and the line was in this code.
        let table = lints
            .entry(tool)
            .or_insert_with(toml_edit::table)
            .as_table_mut()
            .ok_or_else(|| format!("[lints.{tool}] is in the manifest but is not a table"))?;

        let fresh = match keeping {
            0 => toml_edit::value(level.written()),
            keeping => {
                let mut written = toml_edit::InlineTable::new();
                written.insert("level", level.written().into());
                written.insert("priority", keeping.into());
                toml_edit::value(written)
            }
        };

        // In place when the lint is already there. `insert` replaces the
        // ENTRY, and a comment the person wrote above the lint belongs to
        // that entry: changing a level through `insert` deletes it. Measured,
        // not assumed -- the test for it failed before this line existed.
        match table.get_mut(name) {
            Some(already) => *already = fresh,
            None => {
                table.insert(name, fresh);
            }
        }
        Ok(())
    }

    /// **Forgets one lint**, and says whether it was there.
    ///
    /// The tool's table is LEFT behind even when it ends up empty, because
    /// the person's comments live in it and an empty `[lints.clippy]` costs
    /// the build nothing.
    pub fn remove(&mut self, tool: &str, name: &str) -> bool {
        self.doc
            .get_mut("lints")
            .and_then(toml_edit::Item::as_table_like_mut)
            .and_then(|lints| lints.get_mut(tool))
            .and_then(toml_edit::Item::as_table_like_mut)
            .is_some_and(|table| table.remove(name).is_some())
    }

    /// The manifest, to write back to disk.
    pub fn written(&self) -> String {
        self.doc.to_string()
    }

    #[note("lints-lints-priority-of")]
    fn priority_of(&self, tool: &str, name: &str) -> Option<i64> {
        self.doc
            .get("lints")?
            .get(tool)?
            .get(name)?
            .get("priority")?
            .as_integer()
    }
}

#[note("lints-implicit-table")]
fn implicit_table() -> toml_edit::Item {
    let mut table = toml_edit::Table::new();
    table.set_implicit(true);
    toml_edit::Item::Table(table)
}

#[note("lints-read-setting")]
fn read_setting(tool: &str, name: &str, setting: &toml_edit::Item) -> Option<Lint> {
    let (word, priority) = match setting.as_str() {
        Some(word) => (word, 0),
        None => {
            let level = setting.get("level")?.as_str()?;
            let priority = setting
                .get("priority")
                .and_then(toml_edit::Item::as_integer)
                .unwrap_or(0);
            (level, priority)
        }
    };
    Some(Lint {
        tool: tool.to_string(),
        name: name.to_string(),
        level: Level::of_word(word)?,
        priority,
    })
}

#[cfg(test)]
#[path = "test/lints/test.rs"]
mod tests;
