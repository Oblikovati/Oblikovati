// SPDX-License-Identifier: GPL-2.0-only
//! The points of a chart that a person can select (#4412).

use super::{
    pen::PanelPen,
    plot::{Chart, bar_half, tick_text},
};
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls};
use imgui::StyleColor;
use oblikovati_api::{
    types::PLOT_SERIES_BAR,
    wire::{PanelControlSpec, PanelPlotSpec, PlotSeriesSpec},
};

/// A click at this distance in pixels still means the point.
const REACH: f32 = 6.;

/// One point with a key, and the rectangle where a click selects it.
pub(super) struct KeyedPoint<'a> {
    key: &'a str,
    name: String,
    at: [f32; 2],
    low: [f32; 2],
    high: [f32; 2],
}

impl KeyedPoint<'_> {
    /// The distance to the pointer, or `None` when a click there does not mean this point.
    fn distance(&self, [x, y]: [f32; 2]) -> Option<f32> {
        let inside =
            (self.low[0]..=self.high[0]).contains(&x) && (self.low[1]..=self.high[1]).contains(&y);
        inside.then(|| (x - self.at[0]).hypot(y - self.at[1]))
    }
}

/// The points with a key that are in the visible range of the chart.
pub(super) fn keyed_points<'a>(chart: &Chart, plot: &'a PanelPlotSpec) -> Vec<KeyedPoint<'a>> {
    let series = plot.series.iter().flatten();
    series.flat_map(|one| points_of(chart, one)).collect()
}

fn points_of<'a>(chart: &Chart, series: &'a PlotSeriesSpec) -> Vec<KeyedPoint<'a>> {
    let half =
        (series.kind == PLOT_SERIES_BAR).then(|| bar_half(&chart.points(&series.x, &series.y)));
    let values = series.x.iter().flatten().zip(series.y.iter().flatten());
    values
        .zip(series.keys.iter().flatten())
        .filter(|(_, key)| !key.is_empty())
        .filter_map(|((&x, &y), key)| build_keyed_point(chart, series, [x, y], key, half))
        .collect()
}

fn build_keyed_point<'a>(
    chart: &Chart,
    series: &PlotSeriesSpec,
    xy: [f64; 2],
    key: &'a str,
    half: Option<f32>,
) -> Option<KeyedPoint<'a>> {
    let at = chart.place(xy[0], xy[1])?;
    let [low, high] = click_area(chart, at, half);
    let name = point_name(series, key, xy);
    Some(KeyedPoint {
        key,
        name,
        at,
        low,
        high,
    })
}

/// The full bar, or a small square around the point.
fn click_area(chart: &Chart, [x, y]: [f32; 2], half: Option<f32>) -> [[f32; 2]; 2] {
    let Some(half) = half else {
        return [[x - REACH, y - REACH], [x + REACH, y + REACH]];
    };
    let foot = chart.y(0.).unwrap_or(chart.high[1]);
    [[x - half, y.min(foot)], [x + half, y.max(foot)]]
}

fn point_name(series: &PlotSeriesSpec, key: &str, [x, y]: [f64; 2]) -> String {
    let owner = match series.label.is_empty() {
        true => &series.id,
        false => &series.label,
    };
    format!("{owner} {key} ({}, {})", tick_text(x), tick_text(y))
}

/// Mark the selected points and send the key of a point that the person clicks.
/// The area of the chart must be the last item.
pub(super) fn select(pen: &mut PanelPen, control: &PanelControlSpec, points: &[KeyedPoint]) {
    let ui = pen.ui;
    let enabled = !crate::widget_abi::current_item_disabled(ui);
    let clicked = ui.is_item_clicked();
    let pointer = ui.is_item_hovered().then(|| ui.io().mouse_pos);
    let under = pointer.and_then(|pointer| nearest(points, pointer));
    for point in points {
        record_point(pen, point, point.key == control.value, enabled);
    }
    let Some(point) = under else { return };
    draw_mark(pen, point, ui.style_color(StyleColor::Text));
    ui.tooltip(|| ui.plain_text(&point.name));
    if clicked {
        pen.send_value(control, point.key);
    }
}

fn record_point(pen: &PanelPen, point: &KeyedPoint, selected: bool, enabled: bool) {
    let bounds = [point.low[0], point.low[1], point.high[0], point.high[1]];
    crate::accessibility::record_widget_with_checked(
        Role::ListItem,
        &point.name,
        bounds,
        enabled,
        false,
        Some(selected),
    );
    if selected {
        draw_mark(pen, point, crate::theme::brand_accent(pen.ui));
    }
}

fn nearest<'a, 'k>(points: &'a [KeyedPoint<'k>], pointer: [f32; 2]) -> Option<&'a KeyedPoint<'k>> {
    let near = points
        .iter()
        .filter_map(|it| Some((it.distance(pointer)?, it)));
    near.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, point)| point)
}

fn draw_mark(pen: &PanelPen, point: &KeyedPoint, color: [f32; 4]) {
    let middle = pen.ui.style_color(StyleColor::FrameBg);
    crate::widget_abi::filled_circle(pen.ui, point.at, REACH, color);
    crate::widget_abi::filled_circle(pen.ui, point.at, REACH / 2., middle);
}
