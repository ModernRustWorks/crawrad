//! Unit tests for the shelf and the choice.

use super::*;
use crate::acp_registry::parse_registry_json;

fn registry() -> Vec<AcpAgentEntry> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/test/fixtures/registry.json"
    );
    parse_registry_json(&std::fs::read_to_string(path).expect("fixture")).expect("parse")
}

fn empty() -> AcpConfig {
    AcpConfig {
        agent_id: String::new(),
        provider: String::new(),
        installed: Vec::new(),
        ..Default::default()
    }
}

/// **Installing is not choosing.**
///
/// This is the whole point of the split. An agent arriving on the machine
/// must not take over the conversation someone is having with another one.
#[test]
fn installing_an_agent_does_not_make_it_the_one_in_use() {
    let agents = registry();
    let claude = agents
        .iter()
        .find(|a| a.id == "claude-acp")
        .expect("claude");
    let auggie = agents.iter().find(|a| a.id == "auggie").expect("auggie");
    let mut cfg = empty();

    install(claude, &mut cfg);
    assert!(choose("claude-acp", &agents, &mut cfg), "chosen on purpose");
    assert_eq!(cfg.agent_id, "claude-acp");

    // A second agent shows up. The conversation does not move.
    install(auggie, &mut cfg);
    assert_eq!(
        cfg.agent_id, "claude-acp",
        "installing never steals the seat"
    );

    let shelf = on_shelf(&agents, &cfg);
    assert_eq!(shelf.len(), 2, "both are offered");
    let marked: Vec<&str> = shelf
        .iter()
        .filter(|a| a.chosen)
        .map(|a| a.id.as_str())
        .collect();
    assert_eq!(marked, vec!["claude-acp"], "exactly one is marked");
}

/// **What was never installed cannot be chosen**, so a stale list can never
/// point the chat at something that is not there.
#[test]
fn an_agent_that_is_not_on_the_shelf_cannot_be_chosen() {
    let agents = registry();
    let mut cfg = empty();
    assert!(!choose("claude-acp", &agents, &mut cfg), "not installed");
    assert!(cfg.agent_id.is_empty(), "and nothing was recorded");
    assert!(!choose("no-such-agent", &agents, &mut cfg), "not a real id");
}

/// **Removing the agent in use leaves the seat EMPTY.**
///
/// Not promoted to a neighbour: the next message would go somewhere the
/// user never picked, which is exactly the class of surprise this split
/// exists to kill.
#[test]
fn uninstalling_the_one_in_use_leaves_nobody_in_use() {
    let agents = registry();
    let claude = agents
        .iter()
        .find(|a| a.id == "claude-acp")
        .expect("claude");
    let auggie = agents.iter().find(|a| a.id == "auggie").expect("auggie");
    let mut cfg = empty();
    install(claude, &mut cfg);
    install(auggie, &mut cfg);
    assert!(choose("claude-acp", &agents, &mut cfg));

    uninstall(claude, &mut cfg);
    assert!(cfg.agent_id.is_empty(), "the seat is empty, and says so");
    let shelf = on_shelf(&agents, &cfg);
    assert_eq!(shelf.len(), 1, "auggie is still on the shelf");
    assert!(!shelf[0].chosen, "but it was NOT promoted");

    // Taking off an agent that was not in use touches nobody's seat.
    assert!(choose("auggie", &agents, &mut cfg));
    uninstall(claude, &mut cfg);
    assert_eq!(cfg.agent_id, "auggie");
}

/// **The button says one thing at a time**, and it is about the shelf only.
#[test]
fn the_shelf_button_is_install_or_uninstall_and_never_in_use() {
    let agents = registry();
    let claude = agents
        .iter()
        .find(|a| a.id == "claude-acp")
        .expect("claude");
    let mut cfg = empty();

    let before = shelf_action(claude, &cfg);
    assert!(
        matches!(before, ShelfAction::Install | ShelfAction::Needs(_)),
        "not on the shelf yet: {before:?}"
    );
    install(claude, &mut cfg);
    assert_eq!(shelf_action(claude, &cfg), ShelfAction::Uninstall);

    // Being the one in use does NOT change the shelf button: the two
    // questions are separate, which is the point.
    assert!(choose("claude-acp", &agents, &mut cfg));
    assert_eq!(shelf_action(claude, &cfg), ShelfAction::Uninstall);
    assert_eq!(ShelfAction::Uninstall.label(), "Uninstall");
    assert_eq!(ShelfAction::Needs("npx").label(), "Needs Node.js");
    assert!(ShelfAction::Needs("npx").missing().is_some());
    assert!(ShelfAction::Uninstall.missing().is_none());
}

/// **Nobody loses their agent to an update.**
#[test]
fn an_empty_shelf_is_seeded_once_from_the_agent_already_in_use() {
    let agents = registry();
    let mut cfg = AcpConfig {
        agent_id: "claude-acp".into(),
        installed: Vec::new(),
        ..Default::default()
    };
    assert!(seed_once(&agents, &mut cfg), "it filled the shelf");
    assert!(
        cfg.installed.iter().any(|id| id == "claude-acp"),
        "the agent in use is on the shelf: {:?}",
        cfg.installed
    );
    let shelf = on_shelf(&agents, &cfg);
    assert_eq!(
        shelf.iter().filter(|a| a.chosen).count(),
        1,
        "and it is still the one in use"
    );
    // Once, and only once: a shelf someone emptied on purpose stays empty.
    let before = cfg.installed.clone();
    assert!(!seed_once(&agents, &mut cfg), "it does not seed twice");
    assert_eq!(cfg.installed, before);
}

/// **The chat can name the agent that is working.**
///
/// The owner's complaint in his own words: "acho que nem tem recurso para
/// informar qual é o que está selecionado". It guessed by looking for
/// "Claude" or "Gemini" in a string and said "Active" for everything else.
#[test]
fn the_chat_names_the_agent_instead_of_guessing_at_it() {
    let agents = registry();
    let auggie = agents.iter().find(|a| a.id == "auggie").expect("auggie");
    let mut cfg = empty();
    assert_eq!(chosen_name(&agents, &cfg), NOBODY, "and it says so plainly");

    install(auggie, &mut cfg);
    assert!(choose("auggie", &agents, &mut cfg));
    assert_eq!(
        chosen_name(&agents, &cfg),
        "Auggie CLI",
        "the real name, not 'Active'"
    );

    // A command the user typed themselves is named by its provider.
    let typed = AcpConfig {
        agent_id: "custom".into(),
        provider: "My Own Agent".into(),
        ..Default::default()
    };
    assert_eq!(chosen_name(&agents, &typed), "My Own Agent");
}
