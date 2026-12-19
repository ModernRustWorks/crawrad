//! Validation for `.crawflow` game definitions.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use crawrad_note::note;

use crate::flow::{Flow, Scene, Trigger};

/// A validation error or warning found in a [`Flow`].
#[note("game-problem")]
#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// The flow's `start` field is empty.
    MissingStart,
    /// The flow's `start` field names a scene that does not exist.
    UnknownStart { start: String },
    /// A transition's `from` or `to` field names an unknown scene.
    UnknownTransitionScene {
        from: String,
        to: String,
        unknown: String,
    },
    /// A scene cannot be reached from `start` via transitions (warning).
    UnreachableScene { scene: String },
    /// Two scenes share the same name.
    DuplicateScene { scene: String },
    /// Two entities in the same scene share the same name.
    DuplicateEntity { scene: String, entity: String },
    /// Two handlers anywhere in the flow share the same name.
    DuplicateHandler { handler: String },
    /// A scene, entity, or handler name is not a valid Rust identifier.
    InvalidIdentifier { kind: &'static str, name: String },
    /// A collide handler names an entity that does not exist in its scene.
    UnknownCollideEntity {
        scene: String,
        handler: String,
        entity: String,
    },
    /// A collide handler names an entity whose `collides` flag is `false`.
    NonCollidingEntity {
        scene: String,
        handler: String,
        entity: String,
    },
    /// A `Timer` transition has a non-positive or non-finite duration.
    NonPositiveTimer {
        from: String,
        to: String,
        seconds: f64,
    },
}

impl Problem {
    /// Returns `true` when this problem is a non-blocking warning.
    #[note("game-problem-is-warning")]
    pub fn is_warning(&self) -> bool {
        matches!(self, Self::UnreachableScene { .. })
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingStart => write!(
                f,
                "The flow has no `start` scene. Set `start` to the name of your opening scene."
            ),
            Self::UnknownStart { start } => write!(
                f,
                "The `start` scene `{start}` does not exist in `scenes`. Add a scene named `{start}` or fix `start`."
            ),
            Self::UnknownTransitionScene { from, to, unknown } => write!(
                f,
                "A transition from `{from}` to `{to}` names unknown scene `{unknown}`."
            ),
            Self::UnreachableScene { scene } => write!(
                f,
                "Warning: scene `{scene}` cannot be reached from the `start` scene."
            ),
            Self::DuplicateScene { scene } => write!(
                f,
                "Scene `{scene}` is defined more than once. Give every scene a unique name."
            ),
            Self::DuplicateEntity { scene, entity } => write!(
                f,
                "Entity `{entity}` is defined more than once in scene `{scene}`."
            ),
            Self::DuplicateHandler { handler } => write!(
                f,
                "Handler `{handler}` is used more than once. Give every handler a unique snake_case name."
            ),
            Self::InvalidIdentifier { kind, name } => write!(
                f,
                "The {kind} name `{name}` is not a valid identifier (use UpperCamelCase for scenes, snake_case for entities and handlers)."
            ),
            Self::UnknownCollideEntity {
                scene,
                handler,
                entity,
            } => write!(
                f,
                "Collide handler `{handler}` in scene `{scene}` names unknown entity `{entity}`."
            ),
            Self::NonCollidingEntity {
                scene,
                handler,
                entity,
            } => write!(
                f,
                "Collide handler `{handler}` in scene `{scene}` uses `{entity}`, which has `collides: false`."
            ),
            Self::NonPositiveTimer { from, to, seconds } => write!(
                f,
                "Timer transition from `{from}` to `{to}` has duration {seconds}s; it must be greater than 0."
            ),
        }
    }
}

/// Validates a [`Flow`] and returns all errors and warnings.
#[note("game-validate")]
pub fn validate(flow: &Flow) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut scene_names = BTreeSet::new();
    let mut handler_names = BTreeSet::new();
    let mut scene_map: BTreeMap<&str, &Scene> = BTreeMap::new();

    for scene in &flow.scenes {
        if !is_upper_camel(&scene.name) {
            problems.push(Problem::InvalidIdentifier {
                kind: "scene",
                name: scene.name.clone(),
            });
        }
        if !scene_names.insert(scene.name.as_str()) {
            problems.push(Problem::DuplicateScene {
                scene: scene.name.clone(),
            });
        } else {
            scene_map.insert(scene.name.as_str(), scene);
        }

        let mut entity_map: BTreeMap<&str, bool> = BTreeMap::new();
        for entity in &scene.entities {
            if !is_snake_case(&entity.name) {
                problems.push(Problem::InvalidIdentifier {
                    kind: "entity",
                    name: entity.name.clone(),
                });
            }
            if entity_map
                .insert(entity.name.as_str(), entity.collides)
                .is_some()
            {
                problems.push(Problem::DuplicateEntity {
                    scene: scene.name.clone(),
                    entity: entity.name.clone(),
                });
            }
        }

        for h in [&scene.on_enter, &scene.on_update, &scene.on_exit]
            .into_iter()
            .flatten()
        {
            check_handler(h, &mut handler_names, &mut problems);
        }
        for kh in &scene.on_key {
            check_handler(&kh.handler, &mut handler_names, &mut problems);
        }
        let mut collide_handlers_in_scene = BTreeSet::new();
        for ch in &scene.on_collide {
            if collide_handlers_in_scene.insert(ch.handler.as_str()) {
                check_handler(&ch.handler, &mut handler_names, &mut problems);
            }
            for entity_name in [&ch.a, &ch.b] {
                match entity_map.get(entity_name.as_str()) {
                    None => problems.push(Problem::UnknownCollideEntity {
                        scene: scene.name.clone(),
                        handler: ch.handler.clone(),
                        entity: entity_name.clone(),
                    }),
                    Some(false) => problems.push(Problem::NonCollidingEntity {
                        scene: scene.name.clone(),
                        handler: ch.handler.clone(),
                        entity: entity_name.clone(),
                    }),
                    Some(true) => {}
                }
            }
        }
    }

    if flow.start.trim().is_empty() {
        problems.push(Problem::MissingStart);
    } else if !scene_map.contains_key(flow.start.as_str()) {
        problems.push(Problem::UnknownStart {
            start: flow.start.clone(),
        });
    }

    for tr in &flow.transitions {
        if !scene_map.contains_key(tr.from.as_str()) {
            problems.push(Problem::UnknownTransitionScene {
                from: tr.from.clone(),
                to: tr.to.clone(),
                unknown: tr.from.clone(),
            });
        }
        if !scene_map.contains_key(tr.to.as_str()) {
            problems.push(Problem::UnknownTransitionScene {
                from: tr.from.clone(),
                to: tr.to.clone(),
                unknown: tr.to.clone(),
            });
        }
        match &tr.trigger {
            Trigger::Timer(secs) => {
                if !secs.is_finite() || *secs <= 0.0 {
                    problems.push(Problem::NonPositiveTimer {
                        from: tr.from.clone(),
                        to: tr.to.clone(),
                        seconds: *secs,
                    });
                }
            }
            Trigger::Condition(handler) => {
                check_handler(handler, &mut handler_names, &mut problems);
            }
            Trigger::Key(_) => {}
        }
    }

    if scene_map.contains_key(flow.start.as_str()) {
        let mut reachable = BTreeSet::new();
        let mut queue = VecDeque::new();
        reachable.insert(flow.start.as_str());
        queue.push_back(flow.start.as_str());
        while let Some(current) = queue.pop_front() {
            for tr in &flow.transitions {
                if tr.from == current
                    && scene_map.contains_key(tr.to.as_str())
                    && reachable.insert(tr.to.as_str())
                {
                    queue.push_back(tr.to.as_str());
                }
            }
        }
        for scene in &flow.scenes {
            if !reachable.contains(scene.name.as_str()) {
                problems.push(Problem::UnreachableScene {
                    scene: scene.name.clone(),
                });
            }
        }
    }

    problems
}

fn check_handler<'a>(name: &'a str, seen: &mut BTreeSet<&'a str>, problems: &mut Vec<Problem>) {
    if !is_snake_case(name) {
        problems.push(Problem::InvalidIdentifier {
            kind: "handler",
            name: name.to_string(),
        });
    }
    if !seen.insert(name) {
        problems.push(Problem::DuplicateHandler {
            handler: name.to_string(),
        });
    }
}

pub(crate) fn is_upper_camel(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_uppercase() && chars.all(|c| c.is_ascii_alphanumeric()) && !is_rust_keyword(name)
}

pub(crate) fn is_snake_case(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.ends_with('_')
        && !name.contains("__")
        && !is_rust_keyword(name)
}

fn is_rust_keyword(name: &str) -> bool {
    matches!(
        name,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "gen"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "try"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
    )
}
