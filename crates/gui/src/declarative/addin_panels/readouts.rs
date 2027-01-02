// SPDX-License-Identifier: GPL-2.0-only
//! The controls that show something to the person, and the button (#4411).

use super::pen::PanelPen;
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls};
use imgui::{ImColor32, ListClipper, StyleColor, Ui};
use oblikovati_api::{
    types::{
        CALLOUT_ERROR, CALLOUT_SUCCESS, CALLOUT_WARNING, CalloutSeverity, MessageSeverity,
        SEVERITY_ERROR, SEVERITY_WARNING,
    },
    wire::{LogLineSpec, PanelControlSpec},
};

const WARNING: [f32; 4] = [0.96, 0.62, 0.04, 1.];
const LOG_LINES: f32 = 8.;

/// The color of a callout and of the text below a wrong field.
pub(super) fn severity_color(ui: &Ui, severity: CalloutSeverity) -> [f32; 4] {
    match severity {
        CALLOUT_ERROR => crate::theme::error_accent(ui),
        CALLOUT_SUCCESS => crate::theme::success_accent(ui),
        CALLOUT_WARNING => WARNING,
        _ => crate::theme::brand_accent(ui),
    }
}

pub(super) fn label(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.text(&control.text);
}

pub(super) fn button(pen: &mut PanelPen, control: &PanelControlSpec) {
    let clicked = pen.ui.push_button(format!("{}##button", control.text));
    crate::accessibility::record_button(pen.ui, &control.text, true);
    if clicked && !control.command_id.is_empty() {
        pen.run(&control.command_id);
    }
}

/// A note with a colored bar on its left.
pub(super) fn callout(pen: &mut PanelPen, control: &PanelControlSpec) {
    let ui = pen.ui;
    let color = severity_color(ui, control.callout_severity);
    let [left, top] = ui.cursor_screen_pos();
    let full = pen.width;
    ui.indent_by(10.);
    pen.width = full - 10.;
    if !control.title.is_empty() {
        pen.colored_text(color, &control.title);
    }
    if !control.text.is_empty() {
        pen.text(&control.text);
    }
    ui.unindent_by(10.);
    pen.width = full;
    let bottom = ui.item_rect_max()[1];
    crate::widget_abi::filled_rect(ui, [left, top], [left + 3., bottom], ImColor32::from(color));
}

/// A name at the left and its value with the unit at the right.
pub(super) fn readout(pen: &mut PanelPen, control: &PanelControlSpec) {
    let ui = pen.ui;
    let start = ui.cursor_pos()[0];
    let value = match control.unit.is_empty() {
        true => control.value.clone(),
        false => format!("{} {}", control.value, control.unit),
    };
    let width = ui.calc_text_size(&value)[0];
    ui.muted_text(&control.text);
    crate::accessibility::record_last_item(ui, Role::StaticText, &control.text, true);
    let caption = ui.item_rect_size()[0] + 8.;
    if caption + width <= pen.width {
        ui.same_line_with_pos(start + pen.width - width);
    }
    pen.ui.plain_text(&value);
}

pub(super) fn progress_bar(pen: &mut PanelPen, control: &PanelControlSpec) {
    let ui = pen.ui;
    pen.caption(control);
    let origin = ui.cursor_screen_pos();
    let size = [pen.width, ui.text_line_height()];
    paint_bar_segment(ui, origin, size, [0., 1.], StyleColor::FrameBg);
    let filled = filled_part(control.progress, ui.time());
    paint_bar_segment(ui, origin, size, filled, StyleColor::PlotHistogram);
    crate::widget_abi::dummy(ui, size);
    let state = if control.progress < 0. {
        "In progress".to_owned()
    } else {
        format!("{:.0} %", control.progress.min(1.) * 100.)
    };
    crate::accessibility::record_last_item(ui, Role::StatusBar, &state, true);
}

fn paint_bar_segment(
    ui: &Ui,
    [left, top]: [f32; 2],
    size: [f32; 2],
    [from, to]: [f32; 2],
    slot: StyleColor,
) {
    let ends = [left + from * size[0], left + to * size[0]];
    let color = ImColor32::from(ui.style_color(slot));
    crate::widget_abi::filled_rect(ui, [ends[0], top], [ends[1], top + size[1]], color);
}

/// The filled part of the bar. A negative progress has no end, thus a short part moves.
pub(super) fn filled_part(progress: f64, seconds: f64) -> [f32; 2] {
    if progress >= 0. {
        return [0., progress.min(1.) as f32];
    }
    let start = (seconds * 0.5).fract() * 1.25 - 0.25;
    [start.max(0.) as f32, (start + 0.25).min(1.) as f32]
}

pub(super) fn log_view(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let ui = pen.ui;
    let lines = control.log_lines.as_deref().unwrap_or_default();
    let size = [pen.width, LOG_LINES * ui.text_line_height_with_spacing()];
    let region = crate::widget_abi::scroll_region(ui, "##log", size);
    if !region.visible {
        return;
    }
    // The log follows its end until the person scrolls up.
    let at_end = ui.scroll_y() >= ui.scroll_max_y();
    let count = i32::try_from(lines.len()).unwrap_or(i32::MAX);
    for index in ListClipper::new(count).begin(ui).iter() {
        draw_log_line(ui, &lines[index as usize]);
    }
    if at_end {
        ui.set_scroll_here_y_with_ratio(1.);
    }
}

fn draw_log_line(ui: &Ui, line: &LogLineSpec) {
    let text = match line.timestamp.is_empty() {
        true => line.text.clone(),
        false => format!("{}  {}", line.timestamp, line.text),
    };
    let color = log_color(ui, line.severity);
    let _color = crate::widget_abi::push_style_color(ui, StyleColor::Text, color);
    ui.plain_text(text);
}

fn log_color(ui: &Ui, severity: MessageSeverity) -> [f32; 4] {
    match severity {
        SEVERITY_ERROR => crate::theme::error_accent(ui),
        SEVERITY_WARNING => WARNING,
        _ => ui.style_color(StyleColor::Text),
    }
}
