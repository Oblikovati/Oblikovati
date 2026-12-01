// SPDX-License-Identifier: GPL-2.0-only
//! Format ribbon panel controls: Show Format toggle and expanded Format dropdowns.
use super::line_type_dialogs::SketchGeometryFormatDialogs;
use super::types::{
    DROPDOWN_LINE_TYPES, GuiSketchGeometryFormatAction, LINE_WEIGHTS_MM, NAMED_COLORS, color_label,
    is_other_line_type, line_type_label, weight_label,
};
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::{ComboBoxFlags, StyleColor, Ui};

const DROPDOWN_WIDTH: f32 = 152.;

/// Draw the `Show Format` toggle button inside the main Format ribbon panel.
pub(crate) fn show_format_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let normal = icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal;
    let (position, size) = if normal {
        ([112., 22.], [108., 20.])
    } else {
        icons.appearance.cell(4)
    };
    icons.cursor(ui, origin, position);
    let enabled = state.authoring == GuiAuthoringContext::Sketch;
    let disabled = ui.begin_disabled(!enabled);
    let lit = ui.style_color(StyleColor::ButtonActive);
    let _highlight = state
        .sketch_geometry_format
        .show_format
        .then(|| ui.push_style_color(StyleColor::Button, lit));
    if icons.button(
        ui,
        "Show Format",
        crate::icons::IconGlyph::Construction,
        size,
    ) && enabled
    {
        actions.push(GuiShellAction::SketchGeometryFormat(
            GuiSketchGeometryFormatAction::ToggleShowFormat,
        ));
    }
    drop(disabled);
}

/// Draw the expanded Format panel (Line Type, Color, Line Weight dropdowns).
/// Returns `true` while any dropdown popup is open so the expansion does not auto-close.
pub(crate) fn expanded_controls(
    ui: &Ui,
    state: &GuiCommandState,
    dialogs: &mut SketchGeometryFormatDialogs,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let enabled = state.authoring == GuiAuthoringContext::Sketch;
    let _disabled = ui.begin_disabled(!enabled);
    let mut popup_open = false;
    popup_open |= line_type_combo(ui, state, dialogs, actions);
    popup_open |= color_combo(ui, state, dialogs, actions);
    popup_open |= line_weight_combo(ui, state, actions);
    popup_open || dialogs.any_open()
}

fn line_type_combo(
    ui: &Ui,
    state: &GuiCommandState,
    dialogs: &mut SketchGeometryFormatDialogs,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let current = &state.sketch_geometry_format.line_type;
    let preview = line_type_label(current);
    let current_is_other = is_other_line_type(current);
    ui.set_next_item_width(DROPDOWN_WIDTH);
    let Some(_combo) = ui.begin_combo_with_flags(
        "##format-line-type",
        &preview,
        ComboBoxFlags::HEIGHT_REGULAR,
    ) else {
        return false;
    };
    for &(label, key) in DROPDOWN_LINE_TYPES {
        let selected = !current_is_other && current.eq_ignore_ascii_case(key);
        if ui.selectable_config(label).selected(selected).build() {
            actions.push(GuiShellAction::SketchGeometryFormat(
                GuiSketchGeometryFormatAction::SetLineType(key.to_owned()),
            ));
        }
    }
    if ui
        .selectable_config("Other")
        .selected(current_is_other)
        .build()
        && !current_is_other
    {
        dialogs.open_select_line_type(state);
    }
    true
}

fn color_combo(
    ui: &Ui,
    state: &GuiCommandState,
    dialogs: &mut SketchGeometryFormatDialogs,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let current = state.sketch_geometry_format.color;
    let preview = color_label(current);
    ui.set_next_item_width(DROPDOWN_WIDTH);
    let Some(_combo) =
        ui.begin_combo_with_flags("##format-color", &preview, ComboBoxFlags::HEIGHT_LARGE)
    else {
        return false;
    };
    if ui
        .selectable_config("Default")
        .selected(current.is_none())
        .build()
    {
        actions.push(GuiShellAction::SketchGeometryFormat(
            GuiSketchGeometryFormatAction::SetColor(None),
        ));
    }
    for &(label, rgb) in NAMED_COLORS {
        let selected = current == Some(rgb);
        if ui.selectable_config(label).selected(selected).build() {
            actions.push(GuiShellAction::SketchGeometryFormat(
                GuiSketchGeometryFormatAction::SetColor(Some(rgb)),
            ));
        }
    }
    if let Some(custom) = dialogs.recent_custom_color() {
        let label = color_label(Some(custom));
        let selected = current == Some(custom);
        if ui.selectable_config(&label).selected(selected).build() {
            actions.push(GuiShellAction::SketchGeometryFormat(
                GuiSketchGeometryFormatAction::SetColor(Some(custom)),
            ));
        }
    }
    if ui.selectable_config("Select").selected(false).build() {
        dialogs.open_color_dialog(current);
    }
    true
}

fn line_weight_combo(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) -> bool {
    let current = state.sketch_geometry_format.line_weight_mm;
    let preview = weight_label(current);
    ui.set_next_item_width(DROPDOWN_WIDTH);
    let Some(_combo) = ui.begin_combo_with_flags(
        "##format-line-weight",
        &preview,
        ComboBoxFlags::HEIGHT_LARGE,
    ) else {
        return false;
    };
    if ui
        .selectable_config("Default")
        .selected(current.is_none())
        .build()
    {
        actions.push(GuiShellAction::SketchGeometryFormat(
            GuiSketchGeometryFormatAction::SetLineWeight(None),
        ));
    }
    for &mm in LINE_WEIGHTS_MM {
        let label = format!("{mm:.2} mm");
        let selected = current.is_some_and(|cur| (cur - mm).abs() < 1e-4);
        if ui.selectable_config(&label).selected(selected).build() {
            actions.push(GuiShellAction::SketchGeometryFormat(
                GuiSketchGeometryFormatAction::SetLineWeight(Some(mm)),
            ));
        }
    }
    true
}
