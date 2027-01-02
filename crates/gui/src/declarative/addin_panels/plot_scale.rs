// SPDX-License-Identifier: GPL-2.0-only
//! The range, the ticks, and the thinning of a chart, without a window (#4411).

use oblikovati_api::{
    types::PLOT_SCALE_LOG10,
    wire::{PanelPlotSpec, PlotAxisSpec, PlotSeriesSpec},
};

/// One axis of a chart. The range is in the space of the axis: the exponent of a logarithmic one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PlotScale {
    pub low: f64,
    pub high: f64,
    pub log: bool,
}

impl PlotScale {
    /// The part of the axis at `value`: 0 is its start and 1 is its end. A logarithmic axis has no
    /// place for zero and for a negative number.
    pub(super) fn part(&self, value: f64) -> Option<f32> {
        let place = (self.placed(value)? - self.low) / (self.high - self.low);
        place.is_finite().then_some(place as f32)
    }

    fn placed(&self, value: f64) -> Option<f64> {
        match self.log {
            true if value > 0. => Some(value.log10()),
            true => None,
            false => Some(value),
        }
    }

    /// The numbers at the axis, at most about `count` of them.
    pub(super) fn ticks(&self, count: usize) -> Vec<f64> {
        let step = nice_step((self.high - self.low) / count.max(1) as f64);
        // A tick between two decades has no short number.
        let step = if self.log { step.max(1.).ceil() } else { step };
        let first = (self.low / step).ceil() as i64;
        let last = (self.high / step + 1e-9/* tol:chart pixels */).floor() as i64;
        let value = |index: i64| match self.log {
            true => 10_f64.powf(index as f64 * step),
            false => index as f64 * step,
        };
        (first..=last).map(value).collect()
    }
}

/// 1, 2, or 5 times a power of ten that is not smaller than `raw`.
fn nice_step(raw: f64) -> f64 {
    let base = 10_f64.powf(raw.log10().floor());
    let factor = [1., 2., 5.].into_iter().find(|factor| factor * base >= raw);
    factor.unwrap_or(10.) * base
}

/// The two axes of a chart: the declared limits, and the data where the add-in gives no limit.
pub(super) fn plot_scales(plot: &PanelPlotSpec) -> [PlotScale; 2] {
    let series = || plot.series.iter().flatten();
    let lines = |axis: &'static str| {
        let lines = plot.reference_lines.iter().flatten();
        lines
            .filter(move |line| line.axis == axis)
            .map(|line| line.value)
    };
    let x = series().flat_map(|one| one.x.iter().flatten().copied());
    let y = series().flat_map(heights);
    [
        scale(&plot.x_axis, x.chain(lines("x"))),
        scale(&plot.y_axis, y.chain(lines("y"))),
    ]
}

fn heights(series: &PlotSeriesSpec) -> impl Iterator<Item = f64> + '_ {
    let columns = [&series.y, &series.y_low, &series.y_high];
    // A bar starts at zero, thus zero must be in the range.
    let foot = (series.kind == oblikovati_api::types::PLOT_SERIES_BAR).then_some(0.);
    columns.into_iter().flatten().flatten().copied().chain(foot)
}

fn scale(axis: &PlotAxisSpec, values: impl Iterator<Item = f64>) -> PlotScale {
    let log = axis.scale == PLOT_SCALE_LOG10;
    let free = PlotScale {
        low: 0.,
        high: 1.,
        log,
    };
    let (low, high) = placed_bounds(free, values);
    let limit = |given: &Option<Box<f64>>| free.placed(**given.as_ref()?);
    let low = limit(&axis.min).unwrap_or(low);
    let high = limit(&axis.max).unwrap_or(high);
    // One value has no range; it goes to the middle of the chart.
    let (low, high) = if low < high {
        (low, high)
    } else {
        (low - 0.5, low + 0.5)
    };
    PlotScale { low, high, log }
}

fn placed_bounds(free: PlotScale, values: impl Iterator<Item = f64>) -> (f64, f64) {
    values
        .filter_map(|value| free.placed(value))
        .filter(|value| value.is_finite())
        .fold(None, |ends: Option<(f64, f64)>, value| {
            let (low, high) = ends.unwrap_or((value, value));
            Some((low.min(value), high.max(value)))
        })
        .unwrap_or((0., 1.))
}

/// The points of a line with at most four of them for each pixel column: the first, the lowest,
/// the highest, and the last. The picture is the same, and ImGui can draw it.
pub(super) fn thin_line(points: Vec<[f32; 2]>, columns: usize) -> Vec<[f32; 2]> {
    if points.len() <= columns.saturating_mul(4) {
        return points;
    }
    let mut kept: Vec<[f32; 2]> = Vec::new();
    for column in points.chunk_by(|a, b| a[0].floor() == b[0].floor()) {
        let by_height = |a: &&[f32; 2], b: &&[f32; 2]| a[1].total_cmp(&b[1]);
        let low = column.iter().min_by(by_height);
        let high = column.iter().max_by(by_height);
        kept.extend(
            column
                .first()
                .into_iter()
                .chain(low)
                .chain(high)
                .chain(column.last()),
        );
    }
    kept
}

/// The data of the chart as text for a spreadsheet, one series after the other.
pub(super) fn plot_csv(plot: &PanelPlotSpec) -> String {
    let mut text = String::from("series,x,y,yLow,yHigh\n");
    for series in plot.series.iter().flatten() {
        let name = if series.label.is_empty() {
            &series.id
        } else {
            &series.label
        };
        let name = format!("\"{}\"", name.replace('"', "\"\""));
        let at = |column: &Option<Vec<f64>>, row: usize| {
            let value = column.as_ref().and_then(|values| values.get(row));
            value.map_or_else(String::new, f64::to_string)
        };
        for (row, x) in series.x.iter().flatten().enumerate() {
            let [y, low, high] = [&series.y, &series.y_low, &series.y_high].map(|c| at(c, row));
            text.push_str(&format!("{name},{x},{y},{low},{high}\n"));
        }
    }
    text
}
