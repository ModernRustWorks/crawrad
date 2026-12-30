//! Where the title, the legend, the axes and the values of a chart go.

use super::{
    Anchor, ChartData, ChartKind, ChartLook, ChartSeries, ChartSpot, LegendPlace, Mark, Round,
    short,
};
use std::f32::consts::TAU;

/// Around everything.
const PAD: f32 = 16.0;
const TITLE_SIZE: f32 = 16.0;
const TITLE_ROOM: f32 = 31.0;
const SUBTITLE_NEAR: f32 = 9.0;
const SUBTITLE_ROOM: f32 = 25.0;
const LEGEND_SIZE: f32 = 12.0;
const LEGEND_LINE: f32 = 18.0;
const LEGEND_GAP: f32 = 12.0;
/// The coloured square of a legend, and what is between it and its name.
const CHIP: f32 = 10.0;
const CHIP_GAP: f32 = 6.0;
const AXIS_SIZE: f32 = 11.5;
/// Under the plot, for the labels.
const LABEL_ROOM: f32 = 26.0;
const AXIS_ROOM: f32 = 44.0;
const BAR: f32 = 24.0;
const LYING_BAR: f32 = 20.0;
/// The background seen between two colours that touch.
const GAP: f32 = 2.0;
const CORNER: f32 = 4.0;
/// A row of the table under a pie.
const PIE_ROW: f32 = 23.0;
/// How far the slice under the pointer goes out.
const PULL: f32 = 7.0;
/// The least a slice takes to have its share written in it.
const SHARE_SHOWN: f64 = 0.08;

/// A chart ready to paint, and where its values are.
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    /// What to paint, in order.
    pub marks: Vec<Mark>,
    bands: Vec<(usize, Frame)>,
    targets: Vec<(ChartSpot, Frame)>,
    round: Option<Pie>,
}

impl Drawing {
    /// The value at a point of the chart. It is enough to be over the label's space:
    /// the nearest of its values is the one meant.
    pub fn at(&self, x: f32, y: f32) -> Option<ChartSpot> {
        if let Some(pie) = &self.round {
            return pie.at(x, y).map(|index| ChartSpot { series: 0, index });
        }
        let (index, _) = self.bands.iter().find(|(_, band)| band.holds(x, y))?;
        self.targets
            .iter()
            .filter(|(spot, _)| spot.index == *index)
            .min_by(|(_, a), (_, b)| a.away(x, y).total_cmp(&b.away(x, y)))
            .map(|(spot, _)| *spot)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Frame {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Frame {
    fn right(&self) -> f32 {
        self.x + self.w
    }

    fn bottom(&self) -> f32 {
        self.y + self.h
    }

    fn holds(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    fn away(&self, x: f32, y: f32) -> f32 {
        let dx = (self.x - x).max(x - self.right()).max(0.0);
        let dy = (self.y - y).max(y - self.bottom()).max(0.0);
        dx.hypot(dy)
    }

    fn cut_top(&mut self, room: f32) {
        self.y += room;
        self.h = (self.h - room).max(0.0);
    }

    fn cut_bottom(&mut self, room: f32) {
        self.h = (self.h - room).max(0.0);
    }
}

#[derive(Debug, Clone, Default)]
struct Pie {
    x: f32,
    y: f32,
    r: f32,
    hole: f32,
    /// The first and the last angle of each slice.
    turns: Vec<(f32, f32)>,
}

impl Pie {
    fn at(&self, x: f32, y: f32) -> Option<usize> {
        let (dx, dy) = (x - self.x, y - self.y);
        let far = dx.hypot(dy);
        if far > self.r || far < self.hole {
            return None;
        }
        let turn = dx.atan2(-dy).rem_euclid(TAU);
        self.turns
            .iter()
            .position(|(from, to)| turn >= *from && turn < *to)
    }
}

/// The width of a text of this size, bold or not.
type Measure<'a> = &'a dyn Fn(&str, f32, bool) -> f32;

struct Pen<'a> {
    look: &'a ChartLook,
    measure: Measure<'a>,
    out: Drawing,
}

impl Pen<'_> {
    fn text(&mut self, text: &str, at: (f32, f32), size: f32, color: [u8; 4], anchor: Anchor) {
        self.write(text, at, (size, false), color, anchor);
    }

    fn write(
        &mut self,
        text: &str,
        (x, y): (f32, f32),
        (size, bold): (f32, bool),
        color: [u8; 4],
        anchor: Anchor,
    ) {
        if !text.is_empty() {
            self.out.marks.push(Mark::Text {
                text: text.to_string(),
                x,
                y,
                size,
                bold,
                color,
                anchor,
            });
        }
    }

    /// `text`, or its beginning and an ellipsis when it is wider than `room`.
    fn fitted(&self, text: &str, room: f32, size: f32, bold: bool) -> String {
        if (self.measure)(text, size, bold) <= room {
            return text.to_string();
        }
        let mut kept = text.to_string();
        while kept.pop().is_some() {
            let shown = format!("{}…", kept.trim_end());
            if (self.measure)(&shown, size, bold) <= room {
                return shown;
            }
        }
        String::new()
    }

    fn line(&mut self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), width: f32, color: [u8; 4]) {
        self.out.marks.push(Mark::Line {
            x0,
            y0,
            x1,
            y1,
            width,
            color,
        });
    }

    fn rect(&mut self, f: Frame, radius: f32, round: Round, color: [u8; 4], edge: Option<[u8; 4]>) {
        if f.w > 0.0 && f.h > 0.0 {
            self.out.marks.push(Mark::Rect {
                x: f.x,
                y: f.y,
                w: f.w,
                h: f.h,
                radius: radius.min(f.w / 2.0).min(f.h / 2.0),
                round,
                color,
                edge,
            });
        }
    }

    fn chip(&mut self, x: f32, middle: f32, color: [u8; 4]) {
        let f = Frame {
            x,
            y: middle - CHIP / 2.0,
            w: CHIP,
            h: CHIP,
        };
        self.rect(f, 2.0, Round::All, color, None);
    }

    fn dot(&mut self, x: f32, y: f32, color: [u8; 4]) {
        for (r, color) in [(6.0, self.look.ink.surface), (4.0, color)] {
            self.out.marks.push(Mark::Dot { x, y, r, color });
        }
    }
}

/// The chart in a box `w` by `h`: what to paint, and where its values are.
///
/// `over` is the value under the pointer, and `measure` gives the width of a text, its
/// size and whether it is bold.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::chart::{ChartData, ChartLook, draw};
/// let data = ChartData::new(["Jan", "Feb"]).with("Store", [42.0, 38.0]);
/// let width = |text: &str, size: f32, _: bool| text.len() as f32 * size * 0.5;
/// let drawing = draw(&data, &ChartLook::default(), (400.0, 300.0), None, &width);
/// assert!(!drawing.marks.is_empty());
/// ```
pub fn draw(
    data: &ChartData,
    look: &ChartLook,
    (w, h): (f32, f32),
    over: Option<ChartSpot>,
    measure: Measure,
) -> Drawing {
    let mut pen = Pen {
        look,
        measure,
        out: Drawing::default(),
    };
    let all = Frame {
        x: 0.0,
        y: 0.0,
        w,
        h,
    };
    let ink = look.ink;
    pen.rect(all, 8.0, Round::All, ink.surface, Some(ink.edge));
    let mut room = Frame {
        x: PAD,
        y: PAD,
        w: (w - 2.0 * PAD).max(0.0),
        h: (h - 2.0 * PAD).max(0.0),
    };
    if !look.title.is_empty() {
        let title = pen.fitted(&look.title, room.w, TITLE_SIZE, true);
        let at = (room.x, room.y + 11.0);
        pen.write(&title, at, (TITLE_SIZE, true), ink.text, Anchor::Start);
        room.cut_top(TITLE_ROOM);
    }
    if !look.subtitle.is_empty() {
        // Close to the title, with the same room under the two of them
        if !look.title.is_empty() {
            room.cut_top(-SUBTITLE_NEAR);
        }
        let line = pen.fitted(&look.subtitle, room.w, LEGEND_SIZE, false);
        let at = (room.x, room.y + 8.0);
        pen.write(&line, at, (LEGEND_SIZE, false), ink.soft, Anchor::Start);
        room.cut_top(SUBTITLE_ROOM);
    }
    let shown = shown(data, look);
    if shown.is_empty() || room.w < 8.0 || room.h < 8.0 {
        return pen.out;
    }
    let over = over.filter(|o| o.index < shown.labels.len() && o.series < shown.series.len());
    if look.kind.is_round() {
        round(&mut pen, &shown, room, over);
    } else {
        room = legend(&mut pen, &shown, room);
        crossed(&mut pen, &shown, room, over);
    }
    pen.out
}

/// The labels the chart has room and colours for. A pie adds the ones left out in a last
/// slice, because its slices are parts of a whole.
fn shown(data: &ChartData, look: &ChartLook) -> ChartData {
    let all = data.labels.len();
    let asked = match look.max_points {
        0 => all,
        most => most.min(all),
    };
    let first = |many: usize| ChartData {
        labels: data.labels[..many].to_vec(),
        series: data
            .series
            .iter()
            .map(|s| ChartSeries {
                name: s.name.clone(),
                values: (0..many)
                    .map(|at| {
                        s.values
                            .get(at)
                            .copied()
                            .flatten()
                            .filter(|v| v.is_finite())
                    })
                    .collect(),
            })
            .collect(),
    };
    if !look.kind.is_round() {
        return first(asked);
    }
    let most = asked.min(look.palette.len().max(1));
    if most == all {
        return first(all);
    }
    let kept = most.saturating_sub(1);
    let mut out = first(kept);
    out.labels.push(look.other_text.clone());
    for (at, series) in out.series.iter_mut().enumerate() {
        let rest = (kept..all).filter_map(|row| data.value(at, row)).sum();
        series.values.push(Some(rest));
    }
    out
}

/// The names of the colours. Gives back what is left for the drawing.
fn legend(pen: &mut Pen, data: &ChartData, mut room: Frame) -> Frame {
    let place = pen.look.legend;
    // One colour with a title says by itself what it is
    if place == LegendPlace::None || (data.series.len() < 2 && !pen.look.title.is_empty()) {
        return room;
    }
    let color = pen.look.ink.text;
    let widest = room.w - CHIP - CHIP_GAP;
    let names: Vec<(String, f32)> = data
        .series
        .iter()
        .map(|s| {
            let name = pen.fitted(&s.name, widest, LEGEND_SIZE, false);
            let w = (pen.measure)(&name, LEGEND_SIZE, false);
            (name, CHIP + CHIP_GAP + w)
        })
        .collect();
    if place == LegendPlace::Right {
        let most = room.w * 0.4;
        let column = names.iter().map(|(_, w)| *w).fold(0.0, f32::max).min(most);
        let x = room.right() - column;
        for (at, (name, _)) in names.iter().enumerate() {
            let y = room.y + LEGEND_LINE * (at as f32 + 0.5);
            if y + LEGEND_LINE / 2.0 > room.bottom() {
                break;
            }
            pen.chip(x, y, pen.look.color(at));
            let name = pen.fitted(name, column - CHIP - CHIP_GAP, LEGEND_SIZE, false);
            let at = (x + CHIP + CHIP_GAP, y);
            pen.text(&name, at, LEGEND_SIZE, color, Anchor::Start);
        }
        room.w -= column + PAD;
        return room;
    }
    // As many lines as the names need, up to a third of the room
    let mut spots = Vec::new();
    let (mut x, mut line) = (0.0, 0);
    for (_, w) in &names {
        if x > 0.0 && x + w > room.w {
            (x, line) = (0.0, line + 1);
        }
        spots.push((x, line));
        x += w + 16.0;
    }
    let most = ((room.h / 3.0 / LEGEND_LINE) as usize).max(1);
    let lines = (line + 1).min(most);
    let tall = lines as f32 * LEGEND_LINE;
    let top = match place {
        LegendPlace::Bottom => room.bottom() - tall,
        _ => room.y,
    };
    for (at, ((x, line), (name, _))) in spots.into_iter().zip(&names).enumerate() {
        if line < lines {
            let y = top + LEGEND_LINE * (line as f32 + 0.5);
            pen.chip(room.x + x, y, pen.look.color(at));
            let at = (room.x + x + CHIP + CHIP_GAP, y);
            pen.text(name, at, LEGEND_SIZE, color, Anchor::Start);
        }
    }
    match place {
        LegendPlace::Bottom => room.cut_bottom(tall + LEGEND_GAP),
        _ => room.cut_top(tall + LEGEND_GAP),
    }
    room
}

/// The values an axis shows: from `low` to `high`, a line at each `step`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub low: f64,
    pub high: f64,
    pub step: f64,
}

impl Scale {
    /// About four steps of a round number, always with the zero.
    pub fn of(least: f64, most: f64) -> Self {
        let (least, most) = (least.min(0.0), most.max(0.0));
        let span = most - least;
        if !span.is_finite() || span <= 0.0 {
            return Self {
                low: 0.0,
                high: 1.0,
                step: 0.25,
            };
        }
        let wanted = span / 4.0;
        let power = 10f64.powf(wanted.log10().floor());
        let step = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0]
            .into_iter()
            .map(|n| n * power)
            .find(|step| *step >= wanted * 0.999_999)
            .unwrap_or(10.0 * power);
        Self {
            low: (least / step + 1e-6).floor() * step,
            high: (most / step - 1e-6).ceil() * step,
            step,
        }
        .with_zero()
    }

    /// `-0.0` is written as a number of its own.
    fn with_zero(mut self) -> Self {
        for end in [&mut self.low, &mut self.high] {
            if end.abs() < self.step / 2.0 {
                *end = 0.0;
            }
        }
        self
    }

    pub fn ticks(&self) -> Vec<f64> {
        let many = ((self.high - self.low) / self.step).round() as usize;
        (0..=many)
            .map(|at| self.low + at as f64 * self.step)
            .map(|v| if v.abs() < self.step / 2.0 { 0.0 } else { v })
            .collect()
    }

    /// Where `value` is, from 0 at `low` to 1 at `high`.
    fn part(&self, value: f64) -> f32 {
        ((value - self.low) / (self.high - self.low)) as f32
    }
}

/// Where each value starts and ends on the axis: from zero, or from the one before it
/// when they are stacked. The ones below zero have a pile of their own.
fn spans(data: &ChartData, stacked: bool) -> Vec<Vec<Option<(f64, f64)>>> {
    let many = data.labels.len();
    let (mut above, mut below) = (vec![0.0; many], vec![0.0; many]);
    data.series
        .iter()
        .map(|series| {
            (0..many)
                .map(|at| {
                    let value = series.values.get(at).copied().flatten()?;
                    if !stacked {
                        return Some((0.0, value));
                    }
                    let pile = match value < 0.0 {
                        true => &mut below[at],
                        false => &mut above[at],
                    };
                    let from = *pile;
                    *pile += value;
                    Some((from, *pile))
                })
                .collect()
        })
        .collect()
}

/// A chart with an axis: lines, areas, columns and bars.
fn crossed(pen: &mut Pen, data: &ChartData, room: Frame, over: Option<ChartSpot>) {
    let stacked = pen.look.stacked && pen.look.kind != ChartKind::Line;
    let spans = spans(data, stacked);
    let ends = || spans.iter().flatten().flatten().map(|(_, to)| *to);
    let scale = Scale::of(ends().fold(0.0, f64::min), ends().fold(0.0, f64::max));
    if pen.look.kind == ChartKind::Bars {
        lying(pen, data, &spans, scale, room);
    } else {
        upright(pen, data, &spans, scale, (room, over));
    }
    if let Some(over) = over {
        tip(pen, data, over, room);
    }
}

type Spans = [Vec<Option<(f64, f64)>>];

fn upright(
    pen: &mut Pen,
    data: &ChartData,
    spans: &Spans,
    scale: Scale,
    (room, over): (Frame, Option<ChartSpot>),
) {
    let ink = pen.look.ink;
    let ticks: Vec<(f64, String)> = scale.ticks().into_iter().map(|v| (v, short(v))).collect();
    let widest = ticks
        .iter()
        .map(|(_, t)| (pen.measure)(t, AXIS_SIZE, false))
        .fold(0.0, f32::max);
    let left = AXIS_ROOM.max(widest + 12.0).min(room.w / 2.0);
    let plot = Frame {
        x: room.x + left,
        y: room.y + 12.0,
        w: (room.w - left - 12.0).max(1.0),
        h: (room.h - 12.0 - LABEL_ROOM).max(1.0),
    };
    let y_of = |v: f64| plot.bottom() - plot.h * scale.part(v);
    // A low chart keeps the texts of its axis apart
    let every = ((AXIS_SIZE + 4.0) * ticks.len() as f32 / plot.h)
        .ceil()
        .max(1.0) as usize;
    for (at, (value, text)) in ticks.iter().enumerate() {
        let y = y_of(*value);
        if *value == 0.0 || pen.look.grid_lines {
            let color = if *value == 0.0 { ink.axis } else { ink.grid };
            pen.line((plot.x, y), (plot.right(), y), 1.0, color);
        }
        if at % every == 0 {
            pen.text(text, (plot.x - 8.0, y), AXIS_SIZE, ink.soft, Anchor::End);
        }
    }
    let many = data.labels.len();
    let lines = pen.look.kind != ChartKind::Columns;
    let slot = plot.w / many as f32;
    let step = (plot.w - 24.0).max(0.0) / (many.max(2) - 1) as f32;
    let x_of = |at: usize| match lines {
        true if many > 1 => plot.x + 12.0 + step * at as f32,
        _ => plot.x + slot * (at as f32 + 0.5),
    };
    let width = if lines && many > 1 { step } else { slot };
    let widest = data
        .labels
        .iter()
        .map(|t| (pen.measure)(t, AXIS_SIZE, false))
        .fold(0.0, f32::max);
    // A long name is cut before most of the names are left out
    let widest = widest.min((plot.w / 4.0).max(width));
    let every = ((widest + 8.0) / width).ceil().max(1.0) as usize;
    for (at, label) in data.labels.iter().enumerate() {
        let x = x_of(at);
        pen.out.bands.push((
            at,
            Frame {
                x: x - width / 2.0,
                y: plot.y,
                w: width,
                h: plot.h + LABEL_ROOM,
            },
        ));
        if at % every == 0 {
            let label = pen.fitted(label, width * every as f32 - 4.0, AXIS_SIZE, false);
            let y = plot.bottom() + 14.0;
            pen.text(&label, (x, y), AXIS_SIZE, ink.soft, Anchor::Middle);
        }
    }
    if lines {
        if let Some(over) = over {
            let x = x_of(over.index);
            pen.line((x, plot.y), (x, plot.bottom()), 1.0, ink.cross);
        }
        // From the last to the first, so that the first is over the others
        for (series, values) in spans.iter().enumerate().rev() {
            let points: Vec<Option<(f32, f32, f32)>> = values
                .iter()
                .enumerate()
                .map(|(at, span)| span.map(|(from, to)| (x_of(at), y_of(from), y_of(to))))
                .collect();
            along(pen, series, &points, over);
        }
        for (series, values) in spans.iter().enumerate() {
            for (index, span) in values.iter().enumerate() {
                let Some((_, to)) = span else { continue };
                let (x, y) = (x_of(index), y_of(*to));
                target(pen, (series, index), (x, y, 0.0, 0.0));
                if pen.look.show_values && index % every == 0 {
                    let text = value_text(pen, data, series, index);
                    let y = (y - 12.0).max(room.y + 4.0);
                    pen.text(&text, (x, y), AXIS_SIZE, ink.text, Anchor::Middle);
                }
            }
        }
        return;
    }
    let stacked = pen.look.stacked;
    let side = if stacked { 1 } else { data.series.len() } as f32;
    let wide = BAR.min(slot * 0.76 / side).max(1.0);
    for (series, values) in spans.iter().enumerate() {
        for (index, span) in values.iter().enumerate() {
            let Some((from, to)) = *span else { continue };
            let shift = if stacked {
                0.0
            } else {
                (series as f32 - (side - 1.0) / 2.0) * wide
            };
            let gap = if side > 1.0 && wide > 6.0 { GAP } else { 0.0 };
            let (y0, y1) = (y_of(from), y_of(to));
            let f = Frame {
                x: x_of(index) + shift - (wide - gap) / 2.0,
                y: y0.min(y1),
                w: wide - gap,
                h: (y0 - y1).abs(),
            };
            let up = to >= from;
            let last = !stacked || is_last(spans, (series, index));
            let round = match (last, up) {
                (false, _) => Round::None,
                (true, true) => Round::Top,
                (true, false) => Round::Bottom,
            };
            target(pen, (series, index), (f.x, f.y, f.w, f.h));
            let f = apart(f, from != 0.0, if up { Side::Bottom } else { Side::Top });
            pen.rect(f, CORNER, round, pen.look.color(series), None);
            if pen.look.show_values && index % every == 0 {
                let text = value_text(pen, data, series, index);
                let x = f.x + f.w / 2.0;
                if stacked {
                    if f.h >= AXIS_SIZE + 4.0 && wide >= (pen.measure)(&text, AXIS_SIZE, false) {
                        let color = on(pen.look.color(series));
                        let at = (x, f.y + f.h / 2.0);
                        pen.text(&text, at, AXIS_SIZE, color, Anchor::Middle);
                    }
                } else {
                    let y = if up { f.y - 9.0 } else { f.bottom() + 9.0 };
                    pen.text(&text, (x, y), AXIS_SIZE, ink.text, Anchor::Middle);
                }
            }
        }
    }
    // Over the columns: what they stand on
    let y = y_of(0.0);
    pen.line((plot.x, y), (plot.right(), y), 1.0, ink.axis);
}

/// One line, the space under it when it is an area, and the dot of its value.
fn along(
    pen: &mut Pen,
    series: usize,
    points: &[Option<(f32, f32, f32)>],
    over: Option<ChartSpot>,
) {
    let color = pen.look.color(series);
    let pairs = || {
        points.windows(2).filter_map(|pair| match pair {
            [Some(a), Some(b)] => Some((*a, *b)),
            _ => None,
        })
    };
    if pen.look.kind == ChartKind::Area {
        for ((x0, base0, y0), (x1, base1, y1)) in pairs() {
            pen.out.marks.push(Mark::Fill {
                x0,
                y0,
                x1,
                y1,
                base0,
                base1,
                color: [color[0], color[1], color[2], 36],
            });
        }
    }
    for ((x0, _, y0), (x1, _, y1)) in pairs() {
        pen.line((x0, y0), (x1, y1), 2.0, color);
    }
    let last = points.iter().rposition(Option::is_some);
    for (at, point) in points.iter().enumerate() {
        let alone = |side: Option<usize>| side.and_then(|s| points.get(s)?.as_ref()).is_none();
        let island = alone(at.checked_sub(1)) && alone(Some(at + 1));
        let marked = over.map_or(Some(at) == last, |o| o.index == at);
        if let Some((x, _, y)) = point
            && (marked || island)
        {
            pen.dot(*x, *y, color);
        }
    }
}

fn target(pen: &mut Pen, (series, index): (usize, usize), (x, y, w, h): (f32, f32, f32, f32)) {
    let spot = ChartSpot { series, index };
    pen.out.targets.push((spot, Frame { x, y, w, h }));
}

fn value_text(pen: &Pen, data: &ChartData, series: usize, index: usize) -> String {
    data.value(series, index)
        .map(|v| pen.look.value_text(v))
        .unwrap_or_default()
}

/// Whether nothing is stacked further than this value, on its side of zero.
fn is_last(spans: &Spans, (series, index): (usize, usize)) -> bool {
    let Some((from, to)) = spans[series][index] else {
        return false;
    };
    let below = to < from;
    spans[series + 1..]
        .iter()
        .filter_map(|values| values[index])
        .all(|(a, b)| a == b || (b < a) != below)
}

enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// Leaves the background seen between a value and the one it stands on.
fn apart(mut f: Frame, stands: bool, side: Side) -> Frame {
    let long = match side {
        Side::Top | Side::Bottom => f.h,
        Side::Left | Side::Right => f.w,
    };
    if !stands || long <= GAP {
        return f;
    }
    match side {
        Side::Top => f.cut_top(GAP),
        Side::Bottom => f.cut_bottom(GAP),
        Side::Left => {
            f.x += GAP;
            f.w -= GAP;
        }
        Side::Right => f.w -= GAP,
    }
    f
}

fn lying(pen: &mut Pen, data: &ChartData, spans: &Spans, scale: Scale, room: Frame) {
    let ink = pen.look.ink;
    let stacked = pen.look.stacked;
    let named = |pen: &Pen, texts: &mut dyn Iterator<Item = String>| {
        texts
            .map(|t| (pen.measure)(&t, AXIS_SIZE, false))
            .fold(0.0, f32::max)
    };
    let names = named(pen, &mut data.labels.iter().cloned()).min(room.w * 0.35);
    // The value is beside its bar: it needs no axis to be read
    let written = !stacked && (data.series.len() == 1 || pen.look.show_values);
    let mut texts =
        (0..data.series.len()).flat_map(|s| (0..data.labels.len()).map(move |i| (s, i)));
    let values = match written {
        true => {
            named(
                pen,
                &mut texts.by_ref().map(|(s, i)| value_text(pen, data, s, i)),
            ) + 8.0
        }
        false => 0.0,
    };
    let many = data.labels.len() as f32;
    let foot = if written { 0.0 } else { LABEL_ROOM };
    let before = if scale.low < 0.0 { values } else { 0.0 };
    let plot = Frame {
        x: room.x + names + 10.0 + before,
        y: room.y,
        w: (room.w - names - 10.0 - before - values).max(1.0),
        h: (room.h - foot).max(1.0),
    };
    // With no axis to round for, the longest bar goes to the end
    let far = |pick: fn(f64, f64) -> f64| {
        let ends = spans.iter().flatten().flatten().map(|(_, to)| *to);
        ends.fold(0.0, pick)
    };
    let (low, high) = match written {
        true => (far(f64::min), far(f64::max)),
        false => (scale.low, scale.high),
    };
    let long = if high > low { high - low } else { 1.0 };
    let x_of = |v: f64| plot.x + plot.w * ((v - low) / long) as f32;
    if !written {
        for value in scale.ticks() {
            let x = x_of(value);
            if pen.look.grid_lines && value != 0.0 {
                pen.line((x, plot.y), (x, plot.bottom()), 1.0, ink.grid);
            }
            let at = (x, plot.bottom() + 14.0);
            pen.text(&short(value), at, AXIS_SIZE, ink.soft, Anchor::Middle);
        }
    }
    let slot = plot.h / many;
    let every = ((AXIS_SIZE + 3.0) / slot).ceil().max(1.0) as usize;
    let side = if stacked { 1 } else { data.series.len() } as f32;
    let tall = LYING_BAR.min(slot * 0.76 / side).max(1.0);
    for (at, label) in data.labels.iter().enumerate() {
        let y = plot.y + slot * at as f32;
        let band = Frame {
            x: room.x,
            y,
            w: room.w,
            h: slot,
        };
        pen.out.bands.push((at, band));
        if at % every == 0 {
            let label = pen.fitted(label, names + 1.0, AXIS_SIZE, false);
            let at = (room.x + names, y + slot / 2.0);
            pen.text(&label, at, AXIS_SIZE, ink.text, Anchor::End);
        }
    }
    for (series, values) in spans.iter().enumerate() {
        for (index, span) in values.iter().enumerate() {
            let Some((from, to)) = *span else { continue };
            let shift = if stacked {
                0.0
            } else {
                (series as f32 - (side - 1.0) / 2.0) * tall
            };
            let gap = if side > 1.0 && tall > 6.0 { GAP } else { 0.0 };
            let (x0, x1) = (x_of(from), x_of(to));
            let middle = plot.y + slot * (index as f32 + 0.5) + shift;
            let f = Frame {
                x: x0.min(x1),
                y: middle - (tall - gap) / 2.0,
                w: (x1 - x0).abs(),
                h: tall - gap,
            };
            let ahead = to >= from;
            let last = !stacked || is_last(spans, (series, index));
            let round = match (last, ahead) {
                (false, _) => Round::None,
                (true, true) => Round::Right,
                (true, false) => Round::Left,
            };
            target(pen, (series, index), (f.x, f.y, f.w, f.h));
            let f = apart(f, from != 0.0, if ahead { Side::Left } else { Side::Right });
            pen.rect(f, CORNER, round, pen.look.color(series), None);
            let text = value_text(pen, data, series, index);
            if written && tall >= 8.0 && index % every == 0 {
                let (x, anchor) = match ahead {
                    true => (f.right() + 8.0, Anchor::Start),
                    false => (f.x - 8.0, Anchor::End),
                };
                pen.text(&text, (x, middle), AXIS_SIZE, ink.text, anchor);
            } else if stacked
                && pen.look.show_values
                && f.w >= (pen.measure)(&text, AXIS_SIZE, false) + 6.0
                && tall >= AXIS_SIZE
            {
                let color = on(pen.look.color(series));
                let at = (f.x + f.w / 2.0, middle);
                pen.text(&text, at, AXIS_SIZE, color, Anchor::Middle);
            }
        }
    }
    let x = x_of(0.0);
    pen.line((x, plot.y), (x, plot.bottom()), 1.0, ink.axis);
}

/// White or near black, the one read better over `color`.
pub(super) fn on(color: [u8; 4]) -> [u8; 4] {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        match c <= 0.04045 {
            true => c / 12.92,
            false => ((c + 0.055) / 1.055).powf(2.4),
        }
    };
    let light = 0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2]);
    if light > 0.26 {
        [0x14, 0x14, 0x14, 255]
    } else {
        [255, 255, 255, 255]
    }
}

fn round(pen: &mut Pen, data: &ChartData, mut room: Frame, over: Option<ChartSpot>) {
    let ink = pen.look.ink;
    let place = pen.look.legend;
    // A share below zero has no slice
    let values: Vec<f64> = (0..data.labels.len())
        .map(|at| data.value(0, at).unwrap_or(0.0).max(0.0))
        .collect();
    let total: f64 = values.iter().sum();
    if place != LegendPlace::None {
        let mut table = room;
        match place {
            LegendPlace::Right => {
                table.w = (room.w * 0.45).min(220.0);
                table.x = room.right() - table.w;
                room.w -= table.w + PAD;
                let tall = (values.len() as f32 * PIE_ROW).min(room.h);
                table.y += (room.h - tall) / 2.0;
                table.h = tall;
            }
            _ => {
                table.h = (values.len() as f32 * PIE_ROW).min(room.h * 0.55);
                if place == LegendPlace::Bottom {
                    table.y = room.bottom() - table.h;
                    room.cut_bottom(table.h + 6.0);
                } else {
                    room.cut_top(table.h + 6.0);
                }
            }
        }
        rows(pen, data, table);
    }
    let r = (room.w.min(room.h) / 2.0 - 10.0).max(4.0);
    let (x, y) = (room.x + room.w / 2.0, room.y + room.h / 2.0);
    let hole = match pen.look.kind {
        ChartKind::Donut => r * pen.look.hole_size.clamp(0, 90) as f32 / 100.0,
        _ => 0.0,
    };
    let mut pie = Pie {
        x,
        y,
        r,
        hole,
        turns: Vec::new(),
    };
    let mut from = 0.0;
    let mut seen = 0.0;
    for value in &values {
        seen += value;
        let to = if total > 0.0 {
            (seen / total) as f32 * TAU
        } else {
            0.0
        };
        pie.turns.push((from, to));
        from = to;
    }
    let mut shares = Vec::new();
    for (at, (from, to)) in pie.turns.iter().copied().enumerate() {
        if to <= from {
            continue;
        }
        let middle = (from + to) / 2.0;
        let whole = to - from > TAU - 0.001;
        let pull = match over {
            Some(over) if over.index == at && !whole => PULL,
            _ => 0.0,
        };
        let way = |far: f32| (x + far * middle.sin(), y - far * middle.cos());
        let (cx, cy) = way(pull);
        let color = pen.look.color(at);
        pen.out.marks.push(Mark::Slice {
            x: cx,
            y: cy,
            r,
            hole,
            from,
            to,
            color,
        });
        let share = values[at] / total;
        let written = hole == 0.0 || pen.look.show_values;
        if written && share >= SHARE_SHOWN {
            let far = if whole {
                0.0
            } else if hole > 0.0 {
                (r + hole) / 2.0
            } else {
                r * 0.66
            };
            shares.push((way(far + pull), format!("{:.0}%", share * 100.0), on(color)));
        }
    }
    for (at, text, color) in shares {
        if r > 30.0 {
            pen.write(&text, at, (12.0, true), color, Anchor::Middle);
        }
    }
    if hole >= 24.0 {
        let big = 19.0f32.min(hole * 0.5);
        let text = short(total);
        pen.write(&text, (x, y - 5.0), (big, true), ink.text, Anchor::Middle);
        let word = pen.fitted(&pen.look.total_text, hole * 1.6, AXIS_SIZE, false);
        pen.text(&word, (x, y + 14.0), AXIS_SIZE, ink.soft, Anchor::Middle);
    }
    pen.out.round = Some(pie);
}

/// The names of the slices, each with its value.
fn rows(pen: &mut Pen, data: &ChartData, table: Frame) {
    let ink = pen.look.ink;
    let many = data.labels.len();
    let fit = (table.h / PIE_ROW + 0.01) as usize;
    for (at, label) in data.labels.iter().enumerate().take(fit) {
        let y = table.y + PIE_ROW * (at as f32 + 0.5);
        if fit < many && at + 1 == fit {
            let left = format!("+{}", many - at);
            pen.text(&left, (table.x + 20.0, y), 12.5, ink.soft, Anchor::Start);
            break;
        }
        pen.chip(table.x, y, pen.look.color(at));
        let value = value_text(pen, data, 0, at);
        let taken = (pen.measure)(&value, 12.5, false) + 28.0;
        let label = pen.fitted(label, table.w - taken, 12.5, false);
        pen.text(&label, (table.x + 20.0, y), 12.5, ink.text, Anchor::Start);
        pen.text(&value, (table.right(), y), 12.5, ink.text, Anchor::End);
    }
}

/// The values of the label under the pointer, beside it.
fn tip(pen: &mut Pen, data: &ChartData, over: ChartSpot, room: Frame) {
    let ink = pen.look.ink;
    let Some((_, band)) = pen.out.bands.iter().find(|(at, _)| *at == over.index) else {
        return;
    };
    let (x, y) = (band.x + band.w / 2.0, band.y + band.h / 2.0);
    let across = pen.look.kind != ChartKind::Bars;
    let lines: Vec<(usize, String, String)> = data
        .series
        .iter()
        .enumerate()
        .filter(|(at, _)| data.value(*at, over.index).is_some())
        .map(|(at, s)| (at, s.name.clone(), value_text(pen, data, at, over.index)))
        .collect();
    if lines.is_empty() {
        return;
    }
    let title = &data.labels[over.index];
    let wide = lines
        .iter()
        .map(|(_, name, value)| {
            let w = |t: &str| (pen.measure)(t, AXIS_SIZE, false);
            15.0 + w(name) + 18.0 + w(value)
        })
        .fold((pen.measure)(title, AXIS_SIZE, true), f32::max);
    let w = (wide + 24.0).max(142.0).min(room.w);
    let h = 30.0 + 18.0 * lines.len() as f32;
    let left = match across {
        true if x - w - 12.0 >= room.x => x - w - 12.0,
        true => x + 12.0,
        false => room.right() - w,
    };
    let top = if across {
        room.y + room.h * 0.56
    } else if y + 14.0 + h <= room.bottom() {
        y + 14.0
    } else {
        y - 14.0 - h
    };
    let f = Frame {
        x: left.min(room.right() - w).max(room.x),
        y: top.min(room.bottom() - h).max(0.0),
        w,
        h,
    };
    pen.rect(f, 6.0, Round::All, ink.tip, Some(ink.tip_edge));
    let title = pen.fitted(title, w - 24.0, AXIS_SIZE, true);
    let at = (f.x + 12.0, f.y + 15.0);
    pen.write(&title, at, (AXIS_SIZE, true), ink.text, Anchor::Start);
    for (row, (series, name, value)) in lines.iter().enumerate() {
        let y = f.y + 34.0 + 18.0 * row as f32;
        pen.chip(f.x + 12.0, y, pen.look.color(*series));
        let (left, right) = (f.x + 27.0, f.right() - 12.0);
        pen.text(name, (left, y), AXIS_SIZE, ink.soft, Anchor::Start);
        pen.text(value, (right, y), AXIS_SIZE, ink.text, Anchor::End);
    }
}
