//! **What an agent can do in Source Control**, through MCP (#153).
//!
//! The panel already stages, commits, switches branches, reaches the remote,
//! blames and reads conflicts. Until this module an agent could only *read*
//! the panel (`view.get_source_control`), so "commit this" from the chat came
//! back as a request for the person to click.
//!
//! Every tool here goes through the same [`SourceControl`] the panel uses, so
//! an agent meets the same refusals a person does -- a commit with nothing
//! staged, a pull on a branch the remote never saw -- in the same words. A
//! second path to git would have been a second set of rules.
//!
//! **Refusals teach the fix** (the house rule for MCP): a path that is not a
//! change names the tool that lists changes; a discard without `confirm`
//! says what `confirm` is for.

use std::path::Path;

use crawrad_note::note;
use crawrad_vcs::conflict::{Conflicted, Take};
use serde_json::{Value, json};

use crate::source_control::{Action, CommitWay, ShareWay, SourceControl};

/// The tools this module answers, in the order the catalogue lists them.
pub const TOOLS: [&str; 9] = [
    "scm.stage",
    "scm.unstage",
    "scm.discard",
    "scm.commit",
    "scm.switch",
    "scm.share",
    "scm.blame",
    "scm.conflicts",
    "scm.resolve",
];

/// What a tool answers: its data, or the sentence that says why not.
pub type Answer = Result<Value, String>;

/// Whether a tool only reads: the IDE repaints nothing after one of these.
pub fn reads_only(name: &str) -> bool {
    matches!(name, "scm.blame" | "scm.conflicts")
}

/// Opens `project` when the model has not opened it yet (or opened another
/// folder), otherwise refreshes git status in place.
#[note("source-control-tool-ready")]
pub fn ready(sc: &mut SourceControl, project: &Path) -> Result<(), String> {
    if sc.root().is_none() || sc.opened_for() != Some(project) {
        sc.open(project)
    } else {
        sc.refresh()
    }
}

/// [`run`] for the IDE: asks git again before every tool, and says whether
/// the repository may have changed, so the caller repaints.
pub fn run_in(
    sc: &mut SourceControl,
    project: &Path,
    name: &str,
    args: &Value,
) -> Option<(Answer, bool)> {
    if !TOOLS.contains(&name) {
        return None;
    }
    if let Err(why) = ready(sc, project) {
        return Some((Err(why), false));
    }
    let answer = run(sc, name, args)?;
    Some((answer, !reads_only(name)))
}

/// Builds the `view.get_source_control` JSON from the [`SourceControl`] model,
/// attaching drawn row rectangles when available.
#[note("source-control-tool-view-json")]
pub fn view_json(sc: &SourceControl, rects: &[(usize, [f64; 4])]) -> Value {
    let (branch, tracking, why, _can_commit, empty, question) = sc.view_head();
    let rows: Vec<Value> = sc
        .view_rows()
        .into_iter()
        .enumerate()
        .map(
            |(i, (head, text, note, letter, folded, selected, staged, discardable))| {
                let rect = rects.iter().find(|(n, _)| *n == i).map(|(_, r)| *r);
                json!({
                    "head": head,
                    "text": text,
                    "note": note,
                    "letter": letter,
                    "folded": folded,
                    "selected": selected,
                    "staged": staged,
                    "discardable": discardable,
                    "rect": rect,
                })
            },
        )
        .collect();
    json!({
        "branch": branch,
        "tracking": tracking,
        "why": why,
        "empty": empty,
        "question": question,
        "message": sc.message,
        "rows": rows,
    })
}

/// Runs one Source Control tool.
///
/// `None` when `name` is not one of [`TOOLS`]. Otherwise the answer, or the
/// sentence that says why not and what to do instead.
pub fn run(sc: &mut SourceControl, name: &str, args: &Value) -> Option<Result<Value, String>> {
    let answer = match name {
        "scm.stage" => act(sc, Action::Stage, args),
        "scm.unstage" => act(sc, Action::Unstage, args),
        "scm.discard" => discard(sc, args),
        "scm.commit" => commit(sc, args),
        "scm.switch" => switch(sc, args),
        "scm.share" => share(sc, args),
        "scm.blame" => blame(sc, args),
        "scm.conflicts" => conflicts(sc, args),
        "scm.resolve" => resolve(sc, args),
        _ => return None,
    };
    Some(answer)
}

fn root(sc: &SourceControl) -> Result<std::path::PathBuf, String> {
    sc.root()
        .map(Path::to_path_buf)
        .ok_or_else(|| "The open project is not in a git repository.".to_string())
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key].as_str().map(str::trim).filter(|s| !s.is_empty())
}

/// The `paths` argument, each one a change git reports right now.
fn changed_paths(sc: &SourceControl, args: &Value) -> Result<Vec<String>, String> {
    let Some(list) = args["paths"].as_array().filter(|l| !l.is_empty()) else {
        return Err(
            "`paths` is required: the files to act on, as view.get_source_control lists them \
             (relative to the repository, forward slashes)"
                .to_string(),
        );
    };
    let mut paths = Vec::with_capacity(list.len());
    for p in list {
        let Some(p) = p.as_str() else {
            return Err("`paths` holds strings".to_string());
        };
        let p = p.replace('\\', "/");
        if !sc
            .status()
            .changes
            .iter()
            .any(|c| c.path == p || (c.path.ends_with('/') && p.starts_with(&c.path)))
        {
            return Err(format!(
                "`{p}` is not a change git reports; view.get_source_control lists the changes"
            ));
        }
        paths.push(p);
    }
    Ok(paths)
}

fn summary(sc: &SourceControl, said: impl Into<String>) -> Value {
    let staged = sc.status().changes.iter().filter(|c| c.staged()).count();
    json!({
        "said": said.into(),
        "branch": sc.head(),
        "changes": sc.status().changes.len(),
        "staged": staged,
        "conflicted": sc.status().conflicted().len(),
    })
}

fn act(sc: &mut SourceControl, action: Action, args: &Value) -> Result<Value, String> {
    let paths = changed_paths(sc, args)?;
    sc.act(action, &paths)?;
    let verb = match action {
        Action::Stage => "staged",
        Action::Unstage => "unstaged",
        Action::Discard => "discarded",
    };
    Ok(summary(sc, format!("{verb} {}", paths.len())))
}

fn discard(sc: &mut SourceControl, args: &Value) -> Result<Value, String> {
    // The panel asks before it discards; an agent has no bar to answer, so
    // the question is the argument.
    if args["confirm"].as_bool() != Some(true) {
        return Err(
            "discard throws the changes away and cannot be undone: send `confirm: true` \
             to mean it"
                .to_string(),
        );
    }
    act(sc, Action::Discard, args)
}

fn commit(sc: &mut SourceControl, args: &Value) -> Result<Value, String> {
    let way = match text(args, "way").unwrap_or("commit") {
        "commit" => CommitWay::Plain,
        "amend" => CommitWay::Amend,
        "push" => CommitWay::AndPush,
        "sync" => CommitWay::AndSync,
        other => {
            return Err(format!(
                "`way` is commit, amend, push or sync, not `{other}`"
            ));
        }
    };
    match text(args, "message") {
        Some(message) => sc.message = message.to_string(),
        None if way == CommitWay::Amend => {}
        None => return Err("`message` is required: the commit message".to_string()),
    }
    let said = sc.commit_by(way)?;
    Ok(summary(sc, said))
}

fn switch(sc: &mut SourceControl, args: &Value) -> Result<Value, String> {
    let Some(name) = text(args, "branch") else {
        return Err("`branch` is required: the branch to move to".to_string());
    };
    sc.new_branch = name.to_string();
    if args["create"].as_bool() == Some(true) {
        let said = sc.start_branch()?;
        return Ok(summary(sc, said));
    }
    // The menu filters by what is typed, so the branch is looked up among
    // the rows it would draw -- the same lookup a click goes through.
    sc.open_branches()?;
    let Some(at) = sc.view_branches().iter().position(|(b, _)| b == name) else {
        sc.close_branches();
        return Err(format!(
            "there is no branch named `{name}`; send `create: true` to start it"
        ));
    };
    let said = sc.switch_at(at)?;
    Ok(summary(sc, said))
}

fn share(sc: &mut SourceControl, args: &Value) -> Result<Value, String> {
    let way = match text(args, "way") {
        Some("pull") => ShareWay::Pull,
        Some("push") => ShareWay::Push,
        Some("sync") => ShareWay::Sync,
        _ => return Err("`way` is required: pull, push or sync".to_string()),
    };
    let at = ShareWay::ALL
        .iter()
        .position(|w| *w == way)
        .unwrap_or_default();
    let said = sc.share_at(at)?;
    Ok(summary(sc, said))
}

/// A file inside the repository, as a path relative to it.
///
/// The MCP guardrails turn every relative `path` into an absolute one under
/// the project before a tool sees it, so an absolute path inside the
/// repository is the ordinary case, not the exception.
fn repo_file(sc: &SourceControl, args: &Value) -> Result<(std::path::PathBuf, String), String> {
    let root = root(sc)?;
    let Some(given) = text(args, "path") else {
        return Err("`path` is required: the file, relative to the repository".to_string());
    };
    let outside = || format!("`{given}` must be a file inside the repository");
    let given_path = Path::new(given);
    let relative = if given_path.is_absolute() {
        let inside = given_path.strip_prefix(&root).ok().map(Path::to_path_buf);
        let inside = inside.or_else(|| {
            // `E:\x` against `E:/x`, or a symlinked folder: compare the
            // real paths before calling it outside.
            let real_root = std::fs::canonicalize(&root).ok()?;
            let real = std::fs::canonicalize(given_path).ok()?;
            real.strip_prefix(real_root).ok().map(Path::to_path_buf)
        });
        inside.ok_or_else(outside)?
    } else {
        given_path.to_path_buf()
    };
    let path = relative.to_string_lossy().replace('\\', "/");
    if path.is_empty() || path.split('/').any(|part| part == "..") {
        return Err(outside());
    }
    Ok((root, path))
}

/// Who last touched each line, as runs of lines that share a commit.
///
/// Runs and not one entry per line: a 2,000-line file blamed line by line
/// is 2,000 records an agent has to read to learn that three commits wrote it.
fn blame(sc: &SourceControl, args: &Value) -> Result<Value, String> {
    let (root, path) = repo_file(sc, args)?;
    let blame = crawrad_vcs::commands::blame(&root, &path)?;
    let mut runs: Vec<Value> = Vec::new();
    let mut open: Option<(usize, Option<String>)> = None;
    let close = |runs: &mut Vec<Value>, from: usize, to: usize| {
        let entry = match blame.at(from) {
            Some(c) => json!({
                "from": from, "to": to, "commit": c.short(), "author": c.author,
                "when": c.when, "subject": c.subject,
            }),
            None => json!({ "from": from, "to": to, "commit": null, "uncommitted": true }),
        };
        runs.push(entry);
    };
    for line in 1..=blame.lines() {
        let key = blame.at(line).map(|c| c.hash.clone());
        match &open {
            Some((_, k)) if *k == key => {}
            Some((from, _)) => {
                close(&mut runs, *from, line - 1);
                open = Some((line, key));
            }
            None => open = Some((line, key)),
        }
    }
    if let Some((from, _)) = open {
        close(&mut runs, from, blame.lines());
    }
    Ok(json!({ "path": path, "lines": blame.lines(), "runs": runs }))
}

fn read_conflicted(root: &Path, path: &str) -> Result<Conflicted, String> {
    let file = root.join(path);
    let text = std::fs::read_to_string(&file).map_err(|e| format!("cannot read {path}: {e}"))?;
    Ok(Conflicted::parse(&text))
}

fn conflicts(sc: &SourceControl, args: &Value) -> Result<Value, String> {
    let (root, path) = repo_file(sc, args)?;
    let found = read_conflicted(&root, &path)?;
    let clashes: Vec<Value> = found
        .clashes()
        .iter()
        .enumerate()
        .map(|(index, c)| {
            json!({
                "clash": index, "start": c.start, "lines": c.lines,
                "ours_label": c.ours_label, "theirs_label": c.theirs_label,
                "ours": c.ours, "theirs": c.theirs, "base": c.base,
            })
        })
        .collect();
    Ok(json!({ "path": path, "clashes": clashes }))
}

/// Settles one clash, or all of them, by writing the file.
///
/// It does not stage: staging is how git is told the conflict is resolved,
/// and that is a decision of its own -- the answer names `scm.stage` when
/// nothing is left.
fn resolve(sc: &mut SourceControl, args: &Value) -> Result<Value, String> {
    let (root, path) = repo_file(sc, args)?;
    let take = match text(args, "take") {
        Some("ours") => Take::Ours,
        Some("theirs") => Take::Theirs,
        Some("both") => Take::Both,
        _ => return Err("`take` is required: ours, theirs or both".to_string()),
    };
    let found = read_conflicted(&root, &path)?;
    let count = found.clashes().len();
    if count == 0 {
        return Err(format!("`{path}` has no conflict markers left"));
    }
    let written = match args["clash"].as_u64() {
        None => found.take_all(take),
        Some(i) if (i as usize) < count => found.take(i as usize, take),
        Some(i) => {
            return Err(format!(
                "`{path}` has {count} clashes, numbered from 0; there is no clash {i} \
                 (scm.conflicts lists them)"
            ));
        }
    };
    crawrad_os::safe_file::write(root.join(&path), &written)
        .map_err(|e| format!("cannot write {path}: {e}"))?;
    let left = Conflicted::parse(&written).clashes().len();
    let said = match left {
        0 => format!("{path} has no clash left; scm.stage marks it resolved"),
        n => format!("{path} has {n} clash(es) left"),
    };
    sc.refresh()?;
    Ok(json!({ "said": said, "path": path, "left": left }))
}

#[cfg(test)]
#[path = "test/source_control_tool/test.rs"]
mod tests;
