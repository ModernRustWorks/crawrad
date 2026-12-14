//! What git says about the open project: the branch, and what changed (#153).
//!
//! The first brick of source control in the IDE. It answers three questions
//! and nothing else: is this folder in a repository, what branch is checked
//! out and how far from its upstream, and which files differ — in the index,
//! in the working tree, or both.
//!
//! **It runs `git` and reads `--porcelain=v2`.** Not a library: the person
//! already has the git they trust, with their config, their credential
//! helper and their hooks, and a second implementation of git inside the IDE
//! would be a second set of answers about the same repository. The porcelain
//! format exists for exactly this and is documented as stable.
//!
//! Every shape read here was measured from real `git status` output, with a
//! repository built for the purpose: an ordinary change, a rename, an
//! untracked file, a staged add, and a conflict. The fixtures are in
//! `src/test/status/`.

#![forbid(unsafe_code)]

pub mod blame;
pub mod commands;
pub mod conflict;
pub mod graph;
pub mod gutter;
pub mod log;
pub mod status;
