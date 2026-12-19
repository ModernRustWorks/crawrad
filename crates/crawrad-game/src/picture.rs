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
const BACKWARD_DROP: f64 = 30.0;
const SELF_LOOP_RISE: f64 = 28.0;
const LABEL_STACK_DY: f64 = 20.0;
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
            nodes[idx] = FlowNode {
                rect: FlowRect {
                    x,
                    y,
                    w: NODE_WIDTH,
                    h,
                },
                title: scene.name.clone(),
                lines,
                start: scene.name == flow.start,
            };
            y += h + ROW_GAP_Y;
        }
    }

    let mut pair_counts: HashMap<(usize, usize), usize> = HashMap::new();
    let mut arrows = Vec::with_capacity(flow.transitions.len());
    for tr in &flow.transitions {
        let (Some(&src), Some(&dst)) = (
            scene_index.get(tr.from.as_str()),
            scene_index.get(tr.to.as_str()),
        ) else {
            continue;
        };
        let (points, mut label_at) = route_arrow(
            nodes[src].rect,
            ranks[src],
            nodes[dst].rect,
            ranks[dst],
            src == dst,
        );
        let count = pair_counts.entry((src, dst)).or_insert(0);
        label_at.1 += (*count as f64) * LABEL_STACK_DY;
        *count += 1;
        arrows.push(FlowArrow {
            points,
            label: trigger_label(&tr.trigger),
            label_at,
        });
    }

    let scene_events = (0..flow.scenes.len())
        .map(|i| scene_events(flow, i))
        .collect();
    FlowPicture {
        nodes,
        arrows,
        selected: selected.filter(|&i| i < flow.scenes.len()),
        scene_events,
    }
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
        return vec!["(empty)".to_string()];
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

fn truncate_chars(s: &str) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(MAX_TEXT_CHARS).collect();
    if chars.next().is_some() {
        format!("{head}\u{2026}")
    } else {
        head
    }
}

fn route_arrow(
    sr: FlowRect,
    src_rank: usize,
    dr: FlowRect,
    dst_rank: usize,
    is_self: bool,
) -> (Vec<(f64, f64)>, (f64, f64)) {
    if is_self {
        let x1 = sr.x + sr.w * 2.0 / 3.0;
        let x2 = sr.x + sr.w / 3.0;
        let y_top = sr.y - SELF_LOOP_RISE;
        let pts = vec![(x1, sr.y), (x1, y_top), (x2, y_top), (x2, sr.y)];
        return (pts, ((x1 + x2) * 0.5, y_top));
    }
    if dst_rank > src_rank {
        let sx = sr.x + sr.w;
        let sy = sr.y + sr.h * 0.5;
        let dx = dr.x;
        let dy = dr.y + dr.h * 0.5;
        if (sy - dy).abs() < 0.5 {
            return (vec![(sx, sy), (dx, dy)], ((sx + dx) * 0.5, sy));
        }
        let mid_x = (sx + dx) * 0.5;
        let pts = vec![(sx, sy), (mid_x, sy), (mid_x, dy), (dx, dy)];
        return (pts, (mid_x, (sy + dy) * 0.5));
    }
    if dst_rank == src_rank {
        let (p0, p1) = if sr.y < dr.y {
            ((sr.x + sr.w * 0.5, sr.y + sr.h), (dr.x + dr.w * 0.5, dr.y))
        } else {
            ((sr.x + sr.w * 0.5, sr.y), (dr.x + dr.w * 0.5, dr.y + dr.h))
        };
        return (vec![p0, p1], ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5));
    }
    let sx = sr.x + sr.w * 0.5;
    let sy = sr.y + sr.h;
    let dx = dr.x + dr.w * 0.5;
    let dy = dr.y + dr.h;
    let low_y = sy.max(dy) + BACKWARD_DROP;
    let pts = vec![(sx, sy), (sx, low_y), (dx, low_y), (dx, dy)];
    (pts, ((sx + dx) * 0.5, low_y))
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
