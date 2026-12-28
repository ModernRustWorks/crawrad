//! Pure layout and event-list projection for a `.crawflow` diagram.

use std::collections::{HashMap, VecDeque};

use crawrad_flow_view::{FlowArrow, FlowEventRow, FlowNode, FlowPicture, FlowRect};
use crawrad_note::note;

use crate::emit::to_snake_case;
use crate::flow::{Flow, Scene, Trigger, Visual};

const NODE_WIDTH: f64 = 220.0;
const HEADER_HEIGHT: f64 = 30.0;
const LINE_HEIGHT: f64 = 18.0;
const BODY_PADDING: f64 = 8.0;
const COL_START_X: f64 = 120.0;
const COL_STEP_X: f64 = 320.0;
const ROW_START_Y: f64 = 60.0;
const ROW_GAP_Y: f64 = 70.0;
const MAX_BODY_LINES: usize = 4;
const MAX_TEXT_CHARS: usize = 22;

/// Computes the 2D node-and-arrow layout and event list for `flow`.
#[note("game-picture")]
pub fn picture(flow: &Flow, selected: Option<usize>) -> FlowPicture {
    let scene_index: HashMap<&str, usize> = flow
        .scenes
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.as_str(), i))
        .collect();

    let ranks = compute_ranks(flow, &scene_index);
    let max_col = ranks.iter().copied().max().unwrap_or(0);

    let mut nodes = vec![FlowNode::default(); flow.scenes.len()];
    for col in 0..=max_col {
        let x = COL_START_X + (col as f64) * COL_STEP_X;
        let mut y = ROW_START_Y;
        for (idx, scene) in flow.scenes.iter().enumerate() {
            if ranks[idx] != col {
                continue;
            }
            let lines = scene_lines(scene);
            let h = HEADER_HEIGHT + BODY_PADDING * 2.0 + (lines.len() as f64) * LINE_HEIGHT;
            let (nx, ny) = match scene.at {
                Some((ax, ay)) => (ax, ay),
                None => {
                    let pos = (x, y);
                    y += h + ROW_GAP_Y;
                    pos
                }
            };
            nodes[idx] = FlowNode {
                rect: FlowRect {
                    x: nx,
                    y: ny,
                    w: NODE_WIDTH,
                    h,
                },
                title: scene.name.clone(),
                lines,
                start: scene.name == flow.start,
            };
        }
    }

    let mut arrows = Vec::with_capacity(flow.transitions.len());
    for tr in &flow.transitions {
        let (Some(&src), Some(&dst)) = (
            scene_index.get(tr.from.as_str()),
            scene_index.get(tr.to.as_str()),
        ) else {
            continue;
        };
        arrows.push(FlowArrow {
            from: src,
            to: dst,
            points: Vec::new(),
            label: trigger_label(&tr.trigger),
            label_at: (0.0, 0.0),
        });
    }

    let scene_events = (0..flow.scenes.len())
        .map(|i| scene_events(flow, i))
        .collect();
    let mut pic = FlowPicture {
        nodes,
        arrows,
        selected: selected.filter(|&i| i < flow.scenes.len()),
        selected_arrow: None,
        scene_events,
        field: None,
    };
    pic.route_arrows();
    pic
}

/// Returns the ordered event rows for `flow.scenes[scene]`, or empty if out of range.
#[note("game-scene-events")]
pub fn scene_events(flow: &Flow, scene: usize) -> Vec<FlowEventRow> {
    let Some(s) = flow.scenes.get(scene) else {
        return Vec::new();
    };
    let mut rows = vec![
        FlowEventRow {
            label: "OnEnter".to_string(),
            handler: s.on_enter.clone(),
        },
        FlowEventRow {
            label: "OnUpdate".to_string(),
            handler: s.on_update.clone(),
        },
        FlowEventRow {
            label: "OnExit".to_string(),
            handler: s.on_exit.clone(),
        },
    ];
    for kh in &s.on_key {
        rows.push(FlowEventRow {
            label: format!("OnKey {}", kh.key.variant_name()),
            handler: Some(kh.handler.clone()),
        });
    }
    for ch in &s.on_collide {
        rows.push(FlowEventRow {
            label: format!("OnCollide {}\u{00d7}{}", ch.a, ch.b),
            handler: Some(ch.handler.clone()),
        });
    }
    for tr in &flow.transitions {
        if tr.from == s.name
            && let Trigger::Condition(h) = &tr.trigger
        {
            rows.push(FlowEventRow {
                label: format!("If {h}"),
                handler: Some(h.clone()),
            });
        }
    }
    rows
}

/// Returns the relative Rust source path (`src/game/<snake>.rs`) for a scene name.
#[note("game-scene-file")]
pub fn scene_file(scene_name: &str) -> String {
    format!("src/game/{}.rs", to_snake_case(scene_name))
}

fn compute_ranks(flow: &Flow, scene_index: &HashMap<&str, usize>) -> Vec<usize> {
    let mut ranks: Vec<Option<usize>> = vec![None; flow.scenes.len()];
    let mut queue = VecDeque::new();
    if let Some(&start_idx) = scene_index.get(flow.start.as_str()) {
        ranks[start_idx] = Some(0);
        queue.push_back(start_idx);
    }
    while let Some(u) = queue.pop_front() {
        let next_rank = ranks[u].unwrap_or(0) + 1;
        let from_name = flow.scenes[u].name.as_str();
        for tr in &flow.transitions {
            if tr.from == from_name
                && let Some(&v) = scene_index.get(tr.to.as_str())
                && ranks[v].is_none()
            {
                ranks[v] = Some(next_rank);
                queue.push_back(v);
            }
        }
    }
    let fallback_rank = ranks.iter().flatten().copied().max().map_or(0, |m| m + 1);
    ranks
        .into_iter()
        .map(|r| r.unwrap_or(fallback_rank))
        .collect()
}

fn scene_lines(scene: &Scene) -> Vec<String> {
    if scene.entities.is_empty() {
        return vec![match wired_events(scene) {
            0 => "(empty)".to_string(),
            1 => "1 event in code".to_string(),
            n => format!("{n} events in code"),
        }];
    }
    let format_entity = |idx: usize| -> String {
        let ent = &scene.entities[idx];
        match &ent.visual {
            Visual::Box { .. } => format!("Box {}", ent.name),
            Visual::Text { text, .. } => format!("Text \"{}\"", truncate_chars(text)),
        }
    };
    if scene.entities.len() <= MAX_BODY_LINES {
        return (0..scene.entities.len()).map(format_entity).collect();
    }
    let mut lines: Vec<String> = (0..MAX_BODY_LINES - 1).map(format_entity).collect();
    lines.push(format!(
        "+{} more",
        scene.entities.len() - (MAX_BODY_LINES - 1)
    ));
    lines
}

/// How many of its events a scene answers in code.
fn wired_events(scene: &Scene) -> usize {
    let own = [&scene.on_enter, &scene.on_update, &scene.on_exit];
    own.iter().filter(|e| e.is_some()).count() + scene.on_key.len() + scene.on_collide.len()
}

fn truncate_chars(s: &str) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(MAX_TEXT_CHARS).collect();
    if chars.next().is_some() {
        format!("{head}\u{2026}")
    } else {
        head
    }
}

fn trigger_label(trigger: &Trigger) -> String {
    match trigger {
        Trigger::Key(k) => format!("Key {}", k.variant_name()),
        Trigger::Timer(secs) => {
            let num = if secs.fract() == 0.0 {
                format!("{secs:.0}")
            } else {
                format!("{secs}")
            };
            format!("After {num} s")
        }
        Trigger::Condition(h) => format!("If {h}"),
    }
}
