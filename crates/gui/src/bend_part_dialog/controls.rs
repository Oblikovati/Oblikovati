// SPDX-License-Identifier: GPL-2.0-only
//! UI controls for the Part Modify Bend Part Properties panel (#3918).
use super::{BendPartDialog, GuiBendPartAction, GuiBendPartPickMode};
use crate::declarative::view_models::feature::{BendDirection, BendMethod, BendSide};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

pub(super) fn draw_selectors(
    dialog: &mut BendPartDialog,
    ui: &Ui,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Input Geometry");
    let line_active = dialog.pick_mode == GuiBendPartPickMode::BendLine;
    let line_label = if dialog.sketch.is_some() && dialog.line_entity.is_some() {
        "1 Line##bend-line"
    } else {
        "Bend Line##bend-line"
    };
    if draw_selector_button(ui, line_label, line_active) {
        dialog.pick_mode = GuiBendPartPickMode::BendLine;
        actions.push(GuiShellAction::BendPart(GuiBendPartAction::SetPickMode(
            GuiBendPartPickMode::BendLine,
        )));
    }
    if dialog.sketch.is_some() {
        ui.same_line();
        if ui.small_button("X##clear-bend-line") {
            dialog.sketch = None;
            dialog.line_entity = None;
            dialog.pick_mode = GuiBendPartPickMode::BendLine;
            actions.push(GuiShellAction::BendPart(GuiBendPartAction::SetPickMode(
                GuiBendPartPickMode::BendLine,
            )));
        }
    }

    let solid_active = dialog.pick_mode == GuiBendPartPickMode::Solid;
    let solid_label = if dialog.body.is_some() {
        "1 Solid##bend-solid"
    } else {
        "Solid##bend-solid"
    };
    if draw_selector_button(ui, solid_label, solid_active) {
        dialog.pick_mode = GuiBendPartPickMode::Solid;
        actions.push(GuiShellAction::BendPart(GuiBendPartAction::SetPickMode(
            GuiBendPartPickMode::Solid,
        )));
    }
    if dialog.body.is_some() {
        ui.same_line();
        if ui.small_button("X##clear-bend-solid") {
            dialog.body = None;
            dialog.pick_mode = GuiBendPartPickMode::Solid;
            actions.push(GuiShellAction::BendPart(GuiBendPartAction::SetPickMode(
                GuiBendPartPickMode::Solid,
            )));
        }
    }
}

pub(super) fn draw_settings(dialog: &mut BendPartDialog, ui: &Ui) {
    ui.separator();
    ui.text("Side");
    ui.same_line();
    for (idx, side) in BendSide::ALL.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        if draw_toggle_button(ui, side.label(), dialog.side == side) {
            dialog.side = side;
        }
    }

    ui.text("Direction");
    ui.same_line();
    for (idx, dir) in BendDirection::ALL.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        if draw_toggle_button(ui, dir.label(), dialog.direction == dir) {
            dialog.direction = dir;
        }
    }

    ui.separator();
    ui.text("Method");
    for method in BendMethod::ALL {
        let selected = dialog.method == method;
        if draw_toggle_button(ui, method.label(), selected) && !selected {
            dialog.switch_method(method);
        }
    }

    draw_method_fields(dialog, ui);
    draw_advanced_properties(dialog, ui);
}

fn draw_method_fields(dialog: &mut BendPartDialog, ui: &Ui) {
    match dialog.method {
        BendMethod::RadiusAndAngle => {
            draw_length_field(ui, "Radius", "##bend-radius", &mut dialog.radius_text);
            draw_angle_field(ui, "Angle", "##bend-angle", &mut dialog.angle_text);
            dialog.sync_from_texts();
        }
        BendMethod::RadiusAndArcLength => {
            draw_length_field(ui, "Radius", "##bend-radius", &mut dialog.radius_text);
            draw_length_field(
                ui,
                "Arc Length",
                "##bend-arc-length",
                &mut dialog.arc_length_text,
            );
            dialog.sync_from_texts();
        }
        BendMethod::ArcLengthAndAngle => {
            draw_length_field(
                ui,
                "Arc Length",
                "##bend-arc-length",
                &mut dialog.arc_length_text,
            );
            draw_angle_field(ui, "Angle", "##bend-angle", &mut dialog.angle_text);
            dialog.sync_from_texts();
        }
    }
}

fn draw_length_field(ui: &Ui, label: &str, id: &str, buf: &mut String) {
    ui.text(label);
    ui.same_line();
    let _width = ui.push_item_width(-1.0);
    ui.input_text(id, buf).build();
}

fn draw_angle_field(ui: &Ui, label: &str, id: &str, buf: &mut String) {
    ui.text(label);
    ui.same_line();
    let _width = ui.push_item_width(-1.0);
    ui.input_text(id, buf).build();
}

fn draw_advanced_properties(dialog: &mut BendPartDialog, ui: &Ui) {
    ui.separator();
    let header_label = if dialog.advanced_open {
        "v Advanced Properties##bend-advanced"
    } else {
        "> Advanced Properties##bend-advanced"
    };
    if ui.button(header_label) {
        dialog.advanced_open = !dialog.advanced_open;
    }
    if dialog.advanced_open {
        ui.checkbox("Bend Minimum", &mut dialog.bend_minimum);
    }
}

pub(super) fn draw_footer(
    dialog: &mut BendPartDialog,
    ui: &Ui,
    state: &GuiCommandState,
    ready_to_commit: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.separator();
    let disabled = ui.begin_disabled(!ready_to_commit);
    if ui.button("OK") {
        dialog.submit(state, false, actions);
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Cancel") {
        dialog.close(actions);
    }
}

fn draw_selector_button(ui: &Ui, label: &str, active: bool) -> bool {
    let color = active
        .then(|| ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive)));
    let clicked = ui.button_with_size(label, [160.0, 0.0]);
    drop(color);
    clicked
}

fn draw_toggle_button(ui: &Ui, label: &str, active: bool) -> bool {
    let color = active
        .then(|| ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive)));
    let clicked = ui.button(label);
    drop(color);
    clicked
}

pub(super) fn parse_length_cm(text: &str) -> Option<f64> {
    let trimmed = text.trim().replace(',', ".");
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, factor) = if let Some(rest) = lower.strip_suffix("mm") {
        (rest.trim(), 0.1)
    } else if let Some(rest) = lower.strip_suffix("cm") {
        (rest.trim(), 1.0)
    } else if let Some(rest) = lower.strip_suffix("in") {
        (rest.trim(), 2.54)
    } else if let Some(rest) = lower.strip_suffix('m') {
        (rest.trim(), 100.0)
    } else {
        (lower.as_str(), 0.1)
    };
    let val: f64 = num_str.parse().ok()?;
    (val.is_finite() && val > 1.0e-6).then_some(val * factor)
}

pub(super) fn parse_angle_rad(text: &str) -> Option<f64> {
    let trimmed = text.trim().replace(',', ".");
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, is_rad) = if let Some(rest) = lower.strip_suffix("rad") {
        (rest.trim(), true)
    } else if let Some(rest) = lower.strip_suffix("deg") {
        (rest.trim(), false)
    } else if let Some(rest) = lower.strip_suffix('°') {
        (rest.trim(), false)
    } else {
        (lower.as_str(), false)
    };
    let val: f64 = num_str.parse().ok()?;
    let rad = if is_rad { val } else { val.to_radians() };
    (rad.is_finite() && rad > 1.0e-6 && rad < std::f64::consts::TAU - 1.0e-4).then_some(rad)
}

pub(super) fn format_mm(cm: f64) -> String {
    let mm = cm * 10.0;
    if (mm - mm.round()).abs() < 1.0e-4 {
        format!("{} mm", mm.round() as i64)
    } else {
        format!("{mm:.5} mm")
    }
}

pub(super) fn format_deg(rad: f64) -> String {
    let deg = rad.to_degrees();
    if (deg - deg.round()).abs() < 1.0e-4 {
        format!("{} deg", deg.round() as i64)
    } else {
        format!("{deg:.2} deg")
    }
}
