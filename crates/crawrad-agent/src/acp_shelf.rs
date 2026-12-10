//! **The shelf, and the choice** -- two questions, once one button.
//!
//! The owner opened the agent list and found three agents wearing "In use"
//! at once, a card reporting one agent's name over another agent's
//! connection, and no honest answer to "which one am I talking to?". The
//! same button meant *put this on my machine* and *talk to this one*, and a
//! reader could not tell which it had just done (#252).
//!
//! So they are separated, the way the owner drew them:
//!
//! | question | where it is answered | what it looks like |
//! |---|---|---|
//! | which agents do I have? | Options, the registry | Install / Uninstall |
//! | which one works now?    | the chat              | a list, one marked |
//!
//! A list with one mark cannot show three agents in use, and an agent that
//! was never installed cannot be chosen. The shape carries the rule, so no
//! screen has to remember it.

use crate::{AcpConfig, acp_registry::AcpAgentEntry};
use crawrad_note::note;

/// **What the shelf button does for one agent.**
///
/// And nothing else: no connecting, no choosing.
#[note("acp-shelf-shelfaction")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShelfAction {
    /// Not on the shelf: put it there.
    Install,
    /// On the shelf: take it off.
    Uninstall,
    /// It cannot go on the shelf until something else is on the machine.
    Needs(&'static str),
}

impl ShelfAction {
    /// **The word on the button.**
    #[note("acp-shelf-shelfaction-label")]
    pub fn label(self) -> &'static str {
        match self {
            Self::Install => "Install",
            Self::Uninstall => "Uninstall",
            Self::Needs("npx") => "Needs Node.js",
            Self::Needs(_) => "Needs uv",
        }
    }

    /// **What is missing, said in full**, or nothing when nothing is.
    #[note("acp-shelf-shelfaction-missing")]
    pub fn missing(self) -> Option<&'static str> {
        match self {
            Self::Needs("npx") => {
                Some("Node.js (npx) is not found in PATH. Install Node.js from https://nodejs.org/")
            }
            Self::Needs(_) => {
                Some("uv (uvx) is not found in PATH. Install uv from https://docs.astral.sh/uv/")
            }
            _ => None,
        }
    }
}

/// **An agent the chat can offer**: on the shelf, and either chosen or not.
#[note("acp-shelf-onshelf")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnShelf {
    pub id: String,
    pub name: String,
    /// Exactly one entry of a list carries `true`.
    pub chosen: bool,
}

/// **What the shelf button offers for this agent.**
#[note("acp-shelf-shelf-action")]
pub fn shelf_action(agent: &AcpAgentEntry, cfg: &AcpConfig) -> ShelfAction {
    if cfg.installed.iter().any(|id| id == &agent.id) {
        return ShelfAction::Uninstall;
    }
    match agent.distribution_kind() {
        Some("npx") if !crate::acp_registry::is_executable_on_path("npx") => {
            ShelfAction::Needs("npx")
        }
        Some("uvx") if !crate::acp_registry::is_executable_on_path("uvx") => {
            ShelfAction::Needs("uvx")
        }
        _ => ShelfAction::Install,
    }
}

/// **Puts an agent on the shelf.** Already there changes nothing.
///
/// It does NOT choose it. An agent arriving does not interrupt the
/// conversation someone is having with another one.
#[note("acp-shelf-install")]
pub fn install(agent: &AcpAgentEntry, cfg: &mut AcpConfig) {
    if !cfg.installed.iter().any(|id| id == &agent.id) {
        cfg.installed.push(agent.id.clone());
    }
}

/// **Takes an agent off the shelf.**
///
/// Taking away the one being used leaves NOBODY chosen, rather than quietly
/// promoting a neighbour: the chat must say the seat is empty, because the
/// next message would otherwise go somewhere the user did not pick.
#[note("acp-shelf-uninstall")]
pub fn uninstall(agent: &AcpAgentEntry, cfg: &mut AcpConfig) {
    cfg.installed.retain(|id| id != &agent.id);
    if agent.answers_to(cfg.agent_id.trim()) {
        cfg.agent_id.clear();
        cfg.provider.clear();
    }
}

/// **The list the chat shows**, in registry order, with one mark.
#[note("acp-shelf-on-shelf")]
pub fn on_shelf(agents: &[AcpAgentEntry], cfg: &AcpConfig) -> Vec<OnShelf> {
    let chosen = cfg.agent_id.trim();
    agents
        .iter()
        .filter(|a| cfg.installed.iter().any(|id| id == &a.id))
        .map(|a| OnShelf {
            id: a.id.clone(),
            name: a.name.clone(),
            chosen: !chosen.is_empty() && a.answers_to(chosen),
        })
        .collect()
}

/// **Makes one agent the one that works now.**
///
/// Answers whether it took. Only an agent on the shelf can be chosen, so a
/// stale list cannot point the chat at something that is not there.
#[note("acp-shelf-choose")]
pub fn choose(id: &str, agents: &[AcpAgentEntry], cfg: &mut AcpConfig) -> bool {
    let Some(agent) = agents.iter().find(|a| a.id == id) else {
        return false;
    };
    if !cfg.installed.iter().any(|i| i == id) {
        return false;
    }
    agent.remember_in(cfg);
    true
}

/// **The list a chat widget draws**: each name, and whether it is the one.
#[note("acp-shelf-offered")]
pub fn offered(agents: &[AcpAgentEntry], cfg: &AcpConfig) -> Vec<(String, bool)> {
    on_shelf(agents, cfg)
        .into_iter()
        .map(|a| (a.name, a.chosen))
        .collect()
}

/// **Chooses the agent at this place in [`offered`]'s list.**
///
/// By POSITION because that is what a reader clicked, and the list the
/// reader saw is the list this reads: nothing in between can renumber it.
#[note("acp-shelf-choose-nth")]
pub fn choose_nth(nth: usize, agents: &[AcpAgentEntry], cfg: &mut AcpConfig) -> bool {
    let Some(picked) = on_shelf(agents, cfg).get(nth).map(|a| a.id.clone()) else {
        return false;
    };
    choose(&picked, agents, cfg)
}

/// **The name of the agent that works now.**
///
/// The chat used to guess this by looking for "Claude" or "Gemini" inside
/// the provider string, and said "Active" for anything else -- so it could
/// not name the agent the user had picked, which is what they asked it for
/// (#252). An identity makes the real name available.
#[note("acp-shelf-chosen-name")]
pub fn chosen_name(agents: &[AcpAgentEntry], cfg: &AcpConfig) -> String {
    let chosen = cfg.agent_id.trim();
    if chosen.is_empty() {
        return NOBODY.to_string();
    }
    if let Some(a) = agents.iter().find(|a| a.answers_to(chosen)) {
        return a.name.clone();
    }
    // A command the user typed themselves is still an answer, and a better
    // one than "Active".
    match cfg.provider.trim() {
        "" => NOBODY.to_string(),
        own => own.to_string(),
    }
}

/// What the chat says when the seat is empty. It is a sentence, not a blank.
pub const NOBODY: &str = "No agent";

/// **Fills an empty shelf once**, for a config written before there was one.
///
/// Seeds it with the agent already in use and anything genuinely sitting on
/// the disk, so nobody opens the IDE after an update to find their agent
/// gone. Answers whether it changed anything.
///
/// "On the disk" is strict on purpose. `is_installed` says yes for every
/// `npx` agent the moment npx is on the PATH -- all twenty-six of them --
/// and a shelf seeded that way IS the catalogue, which is the wall the
/// shelf exists to replace. An npx agent gets on by being installed on
/// purpose, in Options.
#[note("acp-shelf-seed-once")]
pub fn seed_once(agents: &[AcpAgentEntry], cfg: &mut AcpConfig) -> bool {
    let chosen = cfg.agent_id.trim().to_string();
    if !cfg.installed.is_empty() {
        // THE ONE IN USE IS ALWAYS ON THE SHELF. You cannot be working
        // with an agent that is not there, and the chat's list reading
        // otherwise is how the agent in use disappeared from its own
        // chooser: the shelf was rebuilt from scratch on a launch where
        // that agent was npx and nothing was on the disk to find.
        let seated = agents
            .iter()
            .find(|a| !chosen.is_empty() && a.answers_to(&chosen));
        if let Some(a) = seated
            && !cfg.installed.iter().any(|i| *i == a.id)
        {
            cfg.installed.push(a.id.clone());
            return true;
        }
        return false;
    }
    for a in agents {
        let in_use = !chosen.is_empty() && a.answers_to(&chosen);
        if in_use || a.is_on_disk() {
            cfg.installed.push(a.id.clone());
        }
    }
    !cfg.installed.is_empty()
}

#[cfg(test)]
#[path = "test/acp_shelf/test.rs"]
mod test;
