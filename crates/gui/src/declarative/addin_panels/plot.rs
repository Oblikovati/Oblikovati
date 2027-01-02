// SPDX-License-Identifier: GPL-2.0-only
//! Draw the chart of an add-in panel (#4411).

use super::{
    pen::PanelPen,
    plot_points::{keyed_points, select},
    plot_scale::{PlotScale, plot_csv, plot_scales, thin_line},
};
use crate::{
    GuiAccessibleRole as Role, accessible_controls::AccessibleControls, addin_ui::categorical_color,
};
use imgui::{ImColor32, StyleColor, Ui};
use oblikovati_api::{
    types::{PLOT_SERIES_BAR, PLOT_SERIES_ERROR_BAND, PLOT_SERIES_SCATTER, PLOT_SERIES_STEP},
    wire::{PanelControlSpec, PanelPlotSpec, PlotAxisSpec, PlotSeriesSpec},
};

const DEFAULT_HEIGHT: f32 = 200.;
const TICKS: usize = 5;

/// The rectangle of the data in screen pixels, and its two axes.
pub(super) struct Chart<'a> {
    ui: &'a Ui,
    pub(super) low: [f32; 2],
    pub(super) high: [f32; 2],
    scales: [PlotScale; 2],
}

impl Chart<'_> {
    fn x(&self, value: f64) -> Option<f32> {
        let part = self.scales[0].part(value)?;
        Some(self.low[0] + part * (self.high[0] - self.low[0]))
    }

    pub(super) fn y(&self, value: f64) -> Option<f32> {
        let part = self.scales[1].part(value)?;
        Some(self.high[1] - part * (self.high[1] - self.low[1]))
    }

    /// The pixel of a point, or `None` outside of the visible range.
    pub(super) fn place(&self, x: f64, y: f64) -> Option<[f32; 2]> {
        let at = [self.x(x)?, self.y(y)?];
        let shown = |axis: usize| (self.low[axis]..=self.high[axis]).contains(&at[axis]);
        (shown(0) && shown(1)).then_some(at)
    }

    pub(super) fn points(&self, x: &Option<Vec<f64>>, y: &Option<Vec<f64>>) -> Vec<[f32; 2]> {
        let pairs = x.iter().flatten().zip(y.iter().flatten());
        pairs
            .filter_map(|(x, y)| Some([self.x(*x)?, self.y(*y)?]))
            .collect()
    }

    fn columns(&self) -> usize {
        (self.high[0] - self.low[0]).max(1.) as usize
    }

    fn line(&self, points: &[[f32; 2]], color: [f32; 4]) {
        for pair in points.windows(2) {
            crate::widget_abi::line(self.ui, pair[0], pair[1], color);
        }
    }

    fn rect(&self, a: [f32; 2], b: [f32; 2], color: [f32; 4]) {
        let low = [a[0].min(b[0]), a[1].min(b[1])];
        let high = [a[0].max(b[0]), a[1].max(b[1])];
        crate::widget_abi::filled_rect(self.ui, low, high, ImColor32::from(color));
    }
}

pub(super) fn draw(pen: &mut PanelPen, control: &PanelControlSpec) {
    let Some(plot) = control.plot.as_deref() else {
        return pen.caption(control);
    };
    let title = plot_title(control, plot);
    if !title.is_empty() {
        pen.text(title);
    }
    draw_chart(pen, control, plot);
    let name = if title.is_empty() { &control.id } else { title };
    let label = format!("Chart {name}");
    crate::accessibility::record_last_item(pen.ui, Role::StaticText, &label, true);
    draw_axis_name(pen, &plot.x_axis);
    draw_legend(pen, plot);
    if plot.allow_export {
        draw_export(pen, plot);
    }
}

fn plot_title<'a>(control: &'a PanelControlSpec, plot: &'a PanelPlotSpec) -> &'a str {
    if plot.title.is_empty() {
        &control.text
    } else {
        &plot.title
    }
}

fn draw_chart(pen: &mut PanelPen, control: &PanelControlSpec, plot: &PanelPlotSpec) {
    let (ui, height) = (pen.ui, height_of(plot));
    let chart = place_chart(pen, plot, height);
    let list = ui.get_window_draw_list();
    list.with_clip_rect_intersect(chart.low, chart.high, || {
        for (index, series) in plot.series.iter().flatten().enumerate() {
            draw_series(&chart, series, categorical_color(index));
        }
    });
    draw_reference_lines(&chart, plot);
    let points = keyed_points(&chart, plot);
    if points.is_empty() {
        return crate::widget_abi::dummy(ui, [pen.width, height]);
    }
    crate::widget_abi::invisible_button(ui, c"##points", [pen.width, height]);
    select(pen, control, &points);
}

fn height_of(plot: &PanelPlotSpec) -> f32 {
    match plot.height_px > 0 {
        true => plot.height_px as f32,
        false => DEFAULT_HEIGHT,
    }
}

/// The chart at the cursor, with its frame and its numbers.
fn place_chart<'a>(pen: &PanelPen<'a>, plot: &PanelPlotSpec, height: f32) -> Chart<'a> {
    let (ui, scales) = (pen.ui, plot_scales(plot));
    let line = ui.text_line_height();
    let ticks = scales[1].ticks(TICKS).into_iter().map(tick_text);
    let margin = ticks.map(|t| ui.calc_text_size(t)[0]).fold(0., f32::max) + 6.;
    let [left, top] = ui.cursor_screen_pos();
    let y_label = axis_name(&plot.y_axis);
    let head = if y_label.is_empty() { 0. } else { line + 2. };
    let chart = Chart {
        ui,
        low: [left + margin, top + head + line / 2.],
        high: [left + pen.width - 6., top + height - line - 4.],
        scales,
    };
    let muted = ui.style_color(StyleColor::TextDisabled);
    crate::widget_abi::literal_text(ui, [left, top], muted, &y_label);
    draw_frame(&chart, left, muted);
    chart
}

fn draw_frame(chart: &Chart, left: f32, muted: [f32; 4]) {
    let ui = chart.ui;
    chart.rect(chart.low, chart.high, ui.style_color(StyleColor::FrameBg));
    let grid = [muted[0], muted[1], muted[2], 0.25];
    let line = ui.text_line_height();
    for tick in chart.scales[1].ticks(TICKS) {
        let Some(y) = chart.y(tick) else { continue };
        chart.line(&[[chart.low[0], y], [chart.high[0], y]], grid);
        crate::widget_abi::literal_text(ui, [left, y - line / 2.], muted, &tick_text(tick));
    }
    draw_x_grid(chart, grid, muted);
}

fn draw_x_grid(chart: &Chart, grid: [f32; 4], muted: [f32; 4]) {
    for tick in chart.scales[0].ticks(TICKS) {
        let Some(x) = chart.x(tick) else { continue };
        chart.line(&[[x, chart.low[1]], [x, chart.high[1]]], grid);
        let text = tick_text(tick);
        let half = chart.ui.calc_text_size(&text)[0] / 2.;
        let at = [
            (x - half).min(chart.high[0] - 2. * half),
            chart.high[1] + 2.,
        ];
        crate::widget_abi::literal_text(chart.ui, at, muted, &text);
    }
}

/// A short number: a chart has no space for all digits of a binary fraction.
pub(super) fn tick_text(value: f64) -> String {
    let size = value.abs();
    if size != 0. && !(1e-3..1e5).contains(&size) {
        return format!("{value:.1e}");
    }
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn draw_series(chart: &Chart, series: &PlotSeriesSpec, color: [f32; 4]) {
    let points = chart.points(&series.x, &series.y);
    match &series.kind {
        kind if *kind == PLOT_SERIES_SCATTER => draw_scatter(chart, points, color),
        kind if *kind == PLOT_SERIES_BAR => draw_bars(chart, &points, color),
        kind if *kind == PLOT_SERIES_STEP => {
            let corner = |pair: &[[f32; 2]]| [pair[0], [pair[1][0], pair[0][1]]];
            let mut steps: Vec<_> = points.windows(2).flat_map(corner).collect();
            steps.extend(points.last());
            chart.line(&thin_line(steps, chart.columns()), color);
        }
        kind if *kind == PLOT_SERIES_ERROR_BAND => {
            draw_band(chart, series, color);
            chart.line(&thin_line(points, chart.columns()), color);
        }
        _ => chart.line(&thin_line(points, chart.columns()), color),
    }
}

/// Points at the same place look like one point, thus one of them is sufficient.
fn draw_scatter(chart: &Chart, mut points: Vec<[f32; 2]>, color: [f32; 4]) {
    let place = |point: &[f32; 2]| point.map(|value| (value / 2.) as i32);
    points.sort_by_key(place);
    points.dedup_by_key(|point| place(point));
    for point in points {
        crate::widget_abi::filled_circle(chart.ui, point, 3., color);
    }
}

/// Half of the width of each bar: the nearest two bars do not touch.
pub(super) fn bar_half(points: &[[f32; 2]]) -> f32 {
    let mut places: Vec<f32> = points.iter().map(|point| point[0]).collect();
    places.sort_by(f32::total_cmp);
    let gaps = places.windows(2).map(|pair| pair[1] - pair[0]);
    let gap = gaps.filter(|gap| *gap > 0.).fold(40., f32::min);
    (gap * 0.4).max(0.5)
}

fn draw_bars(chart: &Chart, points: &[[f32; 2]], color: [f32; 4]) {
    let half = bar_half(points);
    let foot = chart.y(0.).unwrap_or(chart.high[1]);
    for [x, y] in points {
        chart.rect([x - half, *y], [x + half, foot], color);
    }
}

fn draw_band(chart: &Chart, series: &PlotSeriesSpec, [r, g, b, _]: [f32; 4]) {
    let low = thin_line(chart.points(&series.x, &series.y_low), chart.columns());
    let high = thin_line(chart.points(&series.x, &series.y_high), chart.columns());
    let quads: Vec<_> = low
        .windows(2)
        .zip(high.windows(2))
        .map(|(low, high)| [low[0], low[1], high[1], high[0]])
        .collect();
    crate::widget_abi::fill_joined_quads(chart.ui, &quads, [r, g, b, 0.25]);
}

fn draw_reference_lines(chart: &Chart, plot: &PanelPlotSpec) {
    let color = crate::theme::error_accent(chart.ui);
    for line in plot.reference_lines.iter().flatten() {
        let ends = match line.axis.as_str() {
            "x" => chart
                .x(line.value)
                .map(|x| [[x, chart.low[1]], [x, chart.high[1]]]),
            _ => chart
                .y(line.value)
                .map(|y| [[chart.low[0], y], [chart.high[0], y]]),
        };
        let Some(ends) = ends else { continue };
        chart.line(&ends, color);
        let at = [ends[0][0] + 4., ends[0][1] + 1.];
        crate::widget_abi::literal_text(chart.ui, at, color, &line.label);
    }
}

fn axis_name(axis: &PlotAxisSpec) -> String {
    match (axis.label.is_empty(), axis.unit.is_empty()) {
        (_, true) => axis.label.clone(),
        (true, false) => format!("[{}]", axis.unit),
        (false, false) => format!("{} [{}]", axis.label, axis.unit),
    }
}

fn draw_axis_name(pen: &PanelPen, axis: &PlotAxisSpec) {
    let name = axis_name(axis);
    if name.is_empty() {
        return;
    }
    let left = pen.ui.cursor_pos()[0];
    let width = pen.ui.calc_text_size(&name)[0];
    let middle = left + ((pen.width - width) / 2.).max(0.);
    crate::widget_abi::cursor_position(pen.ui, [middle, pen.ui.cursor_pos()[1]]);
    pen.ui.muted_text(name);
}

fn draw_legend(pen: &PanelPen, plot: &PanelPlotSpec) {
    let mut used = 0.;
    for (index, series) in plot.series.iter().flatten().enumerate() {
        if !series.label.is_empty() {
            used = draw_legend_entry(pen, index, &series.label, used);
        }
    }
}

fn draw_legend_entry(pen: &PanelPen, index: usize, label: &str, mut used: f32) -> f32 {
    let ui = pen.ui;
    let width = ui.calc_text_size(label)[0] + 26.;
    if used > 0. && used + width <= pen.width {
        ui.same_line_with_spacing(0., 8.);
    } else {
        used = 0.;
    }
    let ([x, y], edge) = (ui.cursor_screen_pos(), ui.text_line_height());
    let color = ImColor32::from(categorical_color(index));
    crate::widget_abi::filled_rect(ui, [x, y + 3.], [x + 10., y + edge - 3.], color);
    crate::widget_abi::dummy(ui, [10., edge]);
    ui.same_line_with_spacing(0., 6.);
    ui.plain_text(label);
    used + width
}

fn draw_export(pen: &PanelPen, plot: &PanelPlotSpec) {
    if pen.ui.small_push_button("Copy data") {
        pen.ui.set_clipboard_text(plot_csv(plot));
    }
    crate::accessibility::record_button(pen.ui, "Copy data", true);
}
