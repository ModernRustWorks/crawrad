//! What the Model and Effort dialog offers, without a window.
use super::*;

/// **An empty offer is not a choice.**
///
/// An agent that lists no levels of effort must leave the row out, not
/// draw an empty combo: a control with nothing in it reads as broken, and
/// the reader clicks it over and over.
#[test]
fn an_offer_with_nothing_in_it_is_not_offered() {
    assert!(!Offer::default().is_offered());
    assert!(
        Offer {
            labels: vec!["Auto".into()],
            at: Some(0),
        }
        .is_offered()
    );
}

/// **The agents offered are the shelf, and the mark is the one in use.**
#[test]
fn the_agents_offered_are_the_ones_on_the_shelf() {
    let agents = crate::acp_registry::search_registry("");
    if agents.is_empty() {
        return; // no catalogue on this machine
    }
    let mut cfg = AcpConfig {
        agent_id: "claude".to_string(),
        installed: Vec::new(),
        ..Default::default()
    };
    crate::acp_shelf::seed_once(&agents, &mut cfg);

    let offer = agents_offered(&agents, &cfg);
    assert_eq!(
        offer.labels.len(),
        cfg.installed.len(),
        "the list IS the shelf: {:?} against {:?}",
        offer.labels,
        cfg.installed
    );
    assert!(
        offer.at.is_some(),
        "the agent in use is marked, or the reader cannot tell who answers"
    );
}
