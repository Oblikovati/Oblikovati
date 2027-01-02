// SPDX-License-Identifier: GPL-2.0-only
//! The cards with the color bar of a scalar result, over the 3D view (#4389).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiFrameEngine, addin_ui::layout_viewport_legend, widget_abi};
use imgui::{Condition, ImColor32, Ui, WindowFlags};
use oblikovati_api::{types::LEGEND_UPPER_LEFT, wire::ViewportLegendSpec};

const PADDING: f32 = 10.;
const BAR_WIDTH: f32 = 22.;
const TICK_GAP: f32 = 8.;
const CARD_ALPHA: f32 = 0.86;

/// A legend of an add-in and the colors of its bar from the least to the greatest value.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiViewportLegend {
    pub spec: ViewportLegendSpec,
    pub colors: Vec<[f32; 4]>,
    /// Texts at places from 0 to 1 on the bar instead of the usual numbers. The first ones are the
    /// most important: a text without room is not shown.
    pub labels: Vec<(f64, String)>,
}

impl GuiViewportLegend {
    /// A bar with the usual numbers of `spec`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiViewportLegend;
    /// let legend = GuiViewportLegend::with_numbers(Default::default(), vec![[1.0; 4]]);
    /// assert!(legend.labels.is_empty());
    /// ```
    pub fn with_numbers(spec: ViewportLegendSpec, colors: Vec<[f32; 4]>) -> Self {
        Self {
            spec,
            colors,
            labels: Vec::new(),
        }
    }
}

/// The legends of one main window.
#[derive(Default)]
pub(crate) struct ViewportLegends {
    legends: Vec<GuiViewportLegend>,
    /// Left, top, right, and bottom of the 3D view.
    area: [f32; 4],
}

impl ViewportLegends {
    pub(crate) fn set_area(&mut self, area: [f32; 4]) {
        self.area = area;
    }

    pub(super) fn draw(&self, ui: &Ui) {
        // The cards of one corner stand side by side.
        let mut in_corner = [0, 0];
        for legend in &self.legends {
            let corner = usize::from(legend.spec.placement == LEGEND_UPPER_LEFT);
            self.draw_card(ui, legend, in_corner[corner]);
            in_corner[corner] += 1;
        }
    }

    fn draw_card(&self, ui: &Ui, legend: &GuiViewportLegend, index: usize) {
        let [left, top, right, bottom] = self.area;
        let card = layout_viewport_legend(&legend.spec, [right - left, bottom - top], index);
        ui.window(format!("##viewport-legend-{}", card.id))
            .position([left + card.x, top + card.y], Condition::Always)
            .size([card.width, card.height], Condition::Always)
            .bg_alpha(CARD_ALPHA)
            // The card is a picture: a click goes to the model.
            .flags(WindowFlags::NO_DECORATION | WindowFlags::NO_INPUTS | WindowFlags::NO_DOCKING)
            .build(|| draw_content(ui, legend, &card.ticks, [card.width, card.height]));
    }
}

fn draw_content(ui: &Ui, legend: &GuiViewportLegend, ticks: &[f64], card: [f32; 2]) {
    ui.plain_text(heading(&legend.spec));
    for line in extremes(&legend.spec) {
        ui.plain_text(&line);
    }
    let line = ui.text_line_height();
    let [left, top] = ui.cursor_screen_pos();
    let end = ui.window_pos()[1] + card[1] - PADDING;
    // Half a line stays free at each end, because a label is centered on its tick.
    let bar = [top + line / 2., end - line / 2.];
    draw_bar(ui, &legend.colors, left, bar);
    if legend.labels.is_empty() {
        draw_ticks(ui, ticks, left, bar);
    } else {
        draw_labels(ui, &legend.labels, left, bar);
    }
}

fn draw_ticks(ui: &Ui, ticks: &[f64], left: f32, bar: [f32; 2]) {
    let line = ui.text_line_height();
    let steps = ticks.len().saturating_sub(1).max(1) as f32;
    let color = ui.style_color(imgui::StyleColor::Text);
    for (index, tick) in ticks.iter().enumerate() {
        let y = bar[1] - (bar[1] - bar[0]) * index as f32 / steps;
        let label = value_text(*tick);
        let place = [left + BAR_WIDTH + TICK_GAP, y - line / 2.];
        widget_abi::literal_text(ui, place, color, &label);
    }
}

fn draw_labels(ui: &Ui, labels: &[(f64, String)], left: f32, bar: [f32; 2]) {
    let line = ui.text_line_height();
    for (y, label) in labels_with_room(labels, bar, line) {
        ui.set_cursor_screen_pos([left + BAR_WIDTH + TICK_GAP, y - line / 2.]);
        ui.plain_text(label);
    }
}

/// The height of each label that covers no label before it.
fn labels_with_room(
    labels: &[(f64, String)],
    [top, bottom]: [f32; 2],
    line: f32,
) -> Vec<(f32, &str)> {
    let mut placed: Vec<(f32, &str)> = Vec::new();
    for (at, label) in labels {
        let y = bottom - (bottom - top) * *at as f32;
        if placed.iter().all(|(other, _)| (other - y).abs() >= line) {
            placed.push((y, label));
        }
    }
    placed
}

/// The greatest value is at the top.
fn draw_bar(ui: &Ui, colors: &[[f32; 4]], left: f32, [top, bottom]: [f32; 2]) {
    let height = (bottom - top) / colors.len().max(1) as f32;
    for (index, color) in colors.iter().rev().enumerate() {
        let from = top + height * index as f32;
        let to = [left + BAR_WIDTH, from + height];
        widget_abi::filled_rect(ui, [left, from], to, ImColor32::from(*color));
    }
}

fn heading(spec: &ViewportLegendSpec) -> String {
    if spec.unit.is_empty() {
        return spec.title.clone();
    }
    format!("{} [{}]", spec.title, spec.unit)
}

fn extremes(spec: &ViewportLegendSpec) -> Vec<String> {
    let peak = spec.peak_value.as_deref().filter(|_| spec.show_peak);
    let least = spec.min_value.as_deref().filter(|_| spec.show_peak);
    let peak = peak.map(|value| format!("Max {}", value_text(*value)));
    let least = least.map(|value| format!("Min {}", value_text(*value)));
    peak.into_iter().chain(least).collect()
}

/// Four significant digits. A very large or a very small number has an exponent.
fn value_text(value: f64) -> String {
    let size = value.abs();
    if size > 0. && !(1e-3..1e5).contains(&size) {
        return format!("{value:.3e}");
    }
    let before = if size >= 1. {
        size.log10().floor() as usize
    } else {
        0
    };
    let text = format!("{value:.*}", 3_usize.saturating_sub(before));
    if !text.contains('.') {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

impl GuiFrameEngine {
    /// Show these legends over the 3D view from the next frame on.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_viewport_legends(Vec::new());
    /// ```
    pub fn set_viewport_legends(&mut self, legends: Vec<GuiViewportLegend>) {
        self.viewport_legends().legends = legends;
    }
}

#[cfg(test)]
mod tests;
