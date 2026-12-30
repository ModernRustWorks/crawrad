//! What a `Chart` shows and where everything in it goes, with no window.
//!
//! The Makepad widget of the program and the canvas of the designer paint the
//! same [`Mark`]s, so what is drawn in the designer is what the program shows.
//! Sizes are in points of the screen, the ones the form is drawn in.

mod layout;

pub use layout::{Drawing, draw};

/// How a chart draws its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartKind {
    /// A line for each value field.
    Line,
    /// A slice for each label.
    Pie,
    /// A pie with a hole, and the total in it.
    Donut,
    /// Upright columns.
    #[default]
    Columns,
    /// Bars from left to right.
    Bars,
    /// Lines, with the space under them filled.
    Area,
}

impl ChartKind {
    /// The kinds, as the Object Inspector lists them.
    pub const KEYS: &'static [&'static str] = &["Line", "Pie", "Donut", "Columns", "Bars", "Area"];

    /// The kind called `key`; an unknown name is `Columns`.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_runtime::chart::ChartKind;
    /// assert_eq!(ChartKind::from_key("Donut"), ChartKind::Donut);
    /// ```
    pub fn from_key(key: &str) -> Self {
        match key {
            "Line" => Self::Line,
            "Pie" => Self::Pie,
            "Donut" => Self::Donut,
            "Bars" => Self::Bars,
            "Area" => Self::Area,
            _ => Self::Columns,
        }
    }

    /// Whether it is round: one value for each label, with no axis.
    pub fn is_round(self) -> bool {
        matches!(self, Self::Pie | Self::Donut)
    }
}

/// Where a chart writes the names of its colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LegendPlace {
    /// Under the title.
    #[default]
    Top,
    /// Under the drawing.
    Bottom,
    /// At the right side of the drawing.
    Right,
    /// Nowhere.
    None,
}

impl LegendPlace {
    /// The places, as the Object Inspector lists them.
    pub const KEYS: &'static [&'static str] = &["Top", "Bottom", "Right", "None"];

    /// The place called `key`; an unknown name is `Top`.
    pub fn from_key(key: &str) -> Self {
        match key {
            "Bottom" => Self::Bottom,
            "Right" => Self::Right,
            "None" => Self::None,
            _ => Self::Top,
        }
    }
}

/// One line, one colour of the columns, or the slices of a pie.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartSeries {
    /// What the legend calls it.
    pub name: String,
    /// A value for each label; `None` where there is none.
    pub values: Vec<Option<f64>>,
}

/// The labels and the values a chart shows.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::chart::ChartData;
/// let data = ChartData::new(["Jan", "Feb"])
///     .with("Store", [42.0, 38.0])
///     .with("Online", [20.0, 20.0]);
/// assert_eq!(data.series.len(), 2);
/// assert_eq!(data.value(1, 0), Some(20.0));
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartData {
    /// A name for each point, from left to right.
    pub labels: Vec<String>,
    /// The values, one series for each colour.
    pub series: Vec<ChartSeries>,
}

impl ChartData {
    /// A chart with these labels and no values yet.
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            series: Vec::new(),
        }
    }

    /// Adds a series, one value for each label.
    pub fn with(mut self, name: &str, values: impl IntoIterator<Item = f64>) -> Self {
        self.series.push(ChartSeries {
            name: name.to_string(),
            values: values.into_iter().map(Some).collect(),
        });
        self
    }

    /// The value of `series` at `index`, when there is a number there.
    pub fn value(&self, series: usize, index: usize) -> Option<f64> {
        let value = *self.series.get(series)?.values.get(index)?;
        value.filter(|v| v.is_finite())
    }

    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty() || self.series.is_empty()
    }

    /// The rows of a table: `label` and `values` name columns, and `cell` gives the text
    /// of a column in a row. A column's title is made of its name.
    ///
    /// # Examples
    ///
    /// ```
    /// use crawrad_runtime::chart::ChartData;
    /// let rows = [["Ana", "184"], ["Bento", "161"]];
    /// let data = ChartData::from_rows(2, "seller", "total_sold", |row, column| {
    ///     Some(rows[row][usize::from(column == "total_sold")].to_string())
    /// });
    /// assert_eq!(data.labels, ["Ana", "Bento"]);
    /// assert_eq!(data.series[0].name, "Total sold");
    /// assert_eq!(data.value(0, 1), Some(161.0));
    /// ```
    pub fn from_rows(
        rows: usize,
        label: &str,
        values: &str,
        cell: impl Fn(usize, &str) -> Option<String>,
    ) -> Self {
        let label = label.trim();
        Self {
            labels: (0..rows)
                .map(|row| cell(row, label).unwrap_or_default())
                .collect(),
            series: field_names(values)
                .map(|field| ChartSeries {
                    name: crawrad_ir::grid_columns::title_from_field(field),
                    values: (0..rows)
                        .map(|row| cell(row, field)?.trim().parse().ok())
                        .collect(),
                })
                .collect(),
        }
    }

    /// What the designer shows before there is a Dataset, or its rows.
    pub fn sample(kind: ChartKind) -> Self {
        if kind.is_round() {
            return Self::new(["Card", "Pix", "Bank slip", "Cash"])
                .with("Sales", [412.0, 318.0, 164.0, 86.0]);
        }
        if kind == ChartKind::Bars {
            return Self::new(["Ana", "Bento", "Davi", "Elisa", "Hugo"])
                .with("Sales", [184.0, 161.0, 118.0, 97.0, 41.0]);
        }
        Self::new(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
            .with("Store", [42.0, 38.0, 46.0, 49.0, 47.0, 52.0])
            .with("Online", [20.0, 20.0, 25.0, 27.0, 27.0, 31.0])
    }
}

/// The names in a list of fields: `store, online` or `store; online`.
pub fn field_names(list: &str) -> impl Iterator<Item = &str> {
    list.split([',', ';'])
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// The colours of a chart that are not its values'.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartInk {
    /// Behind everything.
    pub surface: [u8; 4],
    /// Around it.
    pub edge: [u8; 4],
    /// The title, the values and the names of the bars.
    pub text: [u8; 4],
    /// The axes' texts.
    pub soft: [u8; 4],
    /// The grid lines.
    pub grid: [u8; 4],
    /// The line the values stand on.
    pub axis: [u8; 4],
    /// The line under the pointer.
    pub cross: [u8; 4],
    /// Behind the values under the pointer.
    pub tip: [u8; 4],
    /// Around them.
    pub tip_edge: [u8; 4],
}

impl ChartInk {
    /// On a dark form.
    pub const DARK: Self = Self {
        surface: [0x1f, 0x20, 0x23, 255],
        edge: [0x34, 0x36, 0x3b, 255],
        text: [0xef, 0xef, 0xef, 255],
        soft: [0xa3, 0xa6, 0xad, 255],
        grid: [0x33, 0x35, 0x3a, 255],
        axis: [0x55, 0x58, 0x5f, 255],
        cross: [0x7b, 0x7f, 0x88, 255],
        tip: [0x2c, 0x2e, 0x33, 255],
        tip_edge: [0x4a, 0x4d, 0x55, 255],
    };
    /// On a light form.
    pub const LIGHT: Self = Self {
        surface: [0xff, 0xff, 0xff, 255],
        edge: [0xd4, 0xd6, 0xdb, 255],
        text: [0x1f, 0x20, 0x23, 255],
        soft: [0x5f, 0x63, 0x6b, 255],
        grid: [0xe6, 0xe7, 0xea, 255],
        axis: [0xa9, 0xac, 0xb3, 255],
        cross: [0x8a, 0x8e, 0x97, 255],
        tip: [0xff, 0xff, 0xff, 255],
        tip_edge: [0xc3, 0xc6, 0xcc, 255],
    };
}

/// The colours a chart starts with, told apart also by who does not see them all.
pub const PALETTE: &str = "#338ced, #e76624, #00a888, #d28e05, #e24d8b";

/// The colours written in `list`; the ones of [`PALETTE`] when none is.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::chart::palette;
/// assert_eq!(palette("#ff0000, #00ff00")[1], [0, 255, 0, 255]);
/// assert_eq!(palette("").len(), 5);
/// ```
pub fn palette(list: &str) -> Vec<[u8; 4]> {
    let read = |list: &str| -> Vec<[u8; 4]> {
        field_names(list)
            .filter_map(crate::grid::parse_hex_color)
            .map(|c| [c.r, c.g, c.b, c.a])
            .collect()
    };
    let colors = read(list);
    if colors.is_empty() {
        read(PALETTE)
    } else {
        colors
    }
}

/// How a chart is drawn: the properties of the component.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartLook {
    /// Lines, slices, columns.
    pub kind: ChartKind,
    /// Columns, bars and areas one on top of the other.
    pub stacked: bool,
    /// Written at the top; empty writes none.
    pub title: String,
    /// A smaller line under the title.
    pub subtitle: String,
    /// Where the names of the colours go.
    pub legend: LegendPlace,
    /// The colours of the values, in their order.
    pub palette: Vec<[u8; 4]>,
    /// Writes each value beside its point.
    pub show_values: bool,
    /// A number's mask (`#,##0.00`); empty writes it short (`412K`).
    pub value_format: String,
    /// Draws the lines across the plot.
    pub grid_lines: bool,
    /// How much of a donut is its hole, from 0 to 90 per cent.
    pub hole_size: i64,
    /// How many labels are shown; 0 shows them all.
    pub max_points: usize,
    /// The word under a donut's total.
    pub total_text: String,
    /// The name of the slice made of the ones with no colour of their own.
    pub other_text: String,
    /// The other colours.
    pub ink: ChartInk,
}

impl Default for ChartLook {
    fn default() -> Self {
        Self {
            kind: ChartKind::default(),
            stacked: false,
            title: String::new(),
            subtitle: String::new(),
            legend: LegendPlace::default(),
            palette: palette(PALETTE),
            show_values: false,
            value_format: "#,##0".to_string(),
            grid_lines: true,
            hole_size: 60,
            max_points: 0,
            total_text: "total".to_string(),
            other_text: "Other".to_string(),
            ink: ChartInk::DARK,
        }
    }
}

impl ChartLook {
    /// The colour of the value numbered `index`.
    pub fn color(&self, index: usize) -> [u8; 4] {
        match self.palette.len() {
            0 => self.ink.soft,
            colors => self.palette[index % colors],
        }
    }

    /// A value as the chart writes it.
    pub fn value_text(&self, value: f64) -> String {
        if self.value_format.trim().is_empty() {
            return short(value);
        }
        crawrad_ir::number_format::format_display(&plain(value), &self.value_format)
    }
}

/// A number with no exponent and no rounding dust: `0.1 + 0.2` is `0.3`.
fn plain(value: f64) -> String {
    let text = format!("{value:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "" | "-0" | "-" => "0".to_string(),
        _ => text.to_string(),
    }
}

/// A number in few characters, as the axes write it.
///
/// # Examples
///
/// ```
/// use crawrad_runtime::chart::short;
/// assert_eq!(short(120_000.0), "120K");
/// assert_eq!(short(1_250_000.0), "1.25M");
/// assert_eq!(short(0.5), "0.5");
/// ```
pub fn short(value: f64) -> String {
    let (mut size, mut unit) = (1.0, "");
    for (least, letter) in [(1e3, "K"), (1e6, "M"), (1e9, "B"), (1e12, "T")] {
        // 999,999 is 1M, not 1000K
        if value.abs() >= least * 0.999_995 {
            (size, unit) = (least, letter);
        }
    }
    let part = value / size;
    let decimals = if unit.is_empty() { 4 } else { 2 };
    let scale = 10f64.powi(decimals);
    format!("{}{unit}", plain((part * scale).round() / scale))
}

/// Where a text's `x` is in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// At its left side.
    Start,
    /// In its middle.
    Middle,
    /// At its right side.
    End,
}

/// The corners of a rectangle that are round: the end of a column, away from the axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// None.
    None,
    /// All of them.
    All,
    /// The two of the top.
    Top,
    /// The two of the bottom.
    Bottom,
    /// The two of the right side.
    Right,
    /// The two of the left side.
    Left,
}

/// One thing to paint, in the order it is painted.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    /// A rectangle.
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        round: Round,
        color: [u8; 4],
        edge: Option<[u8; 4]>,
    },
    /// A line.
    Line {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        width: f32,
        color: [u8; 4],
    },
    /// A full circle.
    Dot {
        x: f32,
        y: f32,
        r: f32,
        color: [u8; 4],
    },
    /// A slice, from the angle `from` to `to`, clockwise; 0 is at the top.
    Slice {
        x: f32,
        y: f32,
        r: f32,
        hole: f32,
        from: f32,
        to: f32,
        color: [u8; 4],
    },
    /// What is between a line and `base0`..`base1`, which is below or above it.
    Fill {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        base0: f32,
        base1: f32,
        color: [u8; 4],
    },
    /// A line of text; `y` is the middle of its height.
    Text {
        text: String,
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        color: [u8; 4],
        anchor: Anchor,
    },
}

impl Mark {
    /// The same mark on a screen where each point takes `scale`.
    #[must_use]
    pub fn scaled(mut self, scale: f32) -> Self {
        let sizes: Vec<&mut f32> = match &mut self {
            Self::Rect {
                x, y, w, h, radius, ..
            } => vec![x, y, w, h, radius],
            Self::Line {
                x0,
                y0,
                x1,
                y1,
                width,
                ..
            } => vec![x0, y0, x1, y1, width],
            Self::Dot { x, y, r, .. } => vec![x, y, r],
            // Its angles are the same at any size
            Self::Slice { x, y, r, hole, .. } => vec![x, y, r, hole],
            Self::Fill {
                x0,
                y0,
                x1,
                y1,
                base0,
                base1,
                ..
            } => vec![x0, y0, x1, y1, base0, base1],
            Self::Text { x, y, size, .. } => vec![x, y, size],
        };
        for size in sizes {
            *size *= scale;
        }
        self
    }
}

/// A value of the chart: which series and which label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChartSpot {
    /// The number of the series, from 0.
    pub series: usize,
    /// The number of the label, from 0.
    pub index: usize,
}

#[cfg(test)]
#[path = "test/chart/test.rs"]
mod tests;
