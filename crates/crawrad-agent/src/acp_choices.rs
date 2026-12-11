//! **What the Model and Effort dialog offers**, worked out in one place.
//!
//! Three lists -- the agents on the shelf, the models the agent in use
//! offers, and its levels of effort -- and which item holds in each. The
//! screen that shows them draws; the deciding is here, where it can be
//! read and tested without a window.

use crate::acp::AcpConfig;
use crate::acp_live::LiveAgent;
use crate::acp_registry::AcpAgentEntry;

/// **One list and where it stands**: what is offered, and which one holds.
///
/// # Examples
///
/// ```
/// use crawrad_agent::acp_choices::Offer;
/// let empty = Offer::default();
/// assert!(empty.labels.is_empty());
/// assert_eq!(empty.at, None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    /// The items, in the order they are offered.
    pub labels: Vec<String>,
    /// Which of them holds, if any.
    pub at: Option<usize>,
}

impl Offer {
    /// **Whether there is anything to offer.** An agent with no levels of
    /// effort gets no effort row, rather than an empty one that reads as
    /// broken.
    pub fn is_offered(&self) -> bool {
        !self.labels.is_empty()
    }
}

/// **The agents this person can point the chat at**, and which one is.
pub fn agents_offered(agents: &[AcpAgentEntry], cfg: &AcpConfig) -> Offer {
    let shelf = crate::acp_shelf::offered(agents, cfg);
    Offer {
        at: shelf.iter().position(|(_, chosen)| *chosen),
        labels: shelf.into_iter().map(|(name, _)| name).collect(),
    }
}

/// **One of the agent's own menus**, by the name the protocol gives it.
pub fn menu_offered(live: &LiveAgent, cfg: &AcpConfig, category: &str) -> Offer {
    let Some(menu) = crate::chat_config::menu_or_catalogue(live, cfg, category) else {
        return Offer::default();
    };
    Offer {
        at: menu.items.iter().position(|it| it.selected),
        labels: menu.items.iter().map(|it| it.label.clone()).collect(),
    }
}

/// **Takes the item at this place** in one of the agent's own menus.
///
/// Answers what went wrong, for a screen that has somewhere to say it.
///
/// # Examples
///
/// ```
/// use crawrad_agent::acp_choices::take_in_menu;
/// let mut live = crawrad_agent::acp_live::LiveAgent::default();
/// let mut cfg = crawrad_agent::AcpConfig::default();
/// // An agent that is not up offers no levels of effort, and taking from
/// // them says so. (Models are different: a catalogue answers for them
/// // until the agent does.)
/// assert!(take_in_menu(&mut live, &mut cfg, "thought_level", 0).is_err());
/// ```
pub fn take_in_menu(
    live: &mut LiveAgent,
    cfg: &mut AcpConfig,
    category: &str,
    at: usize,
) -> Result<(), String> {
    let menu = crate::chat_config::menu_or_catalogue(live, cfg, category)
        .ok_or_else(|| format!("{category}: nothing to choose from"))?;
    crate::chat_config::pick(live, cfg, &menu, at)
        .map(|_| ())
        .map_err(|e| format!("Could not change {}: {e}", menu.title))
}

#[cfg(test)]
#[path = "test/acp_choices/test.rs"]
mod tests;
