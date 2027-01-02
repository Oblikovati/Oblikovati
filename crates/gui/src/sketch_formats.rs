// SPDX-License-Identifier: GPL-2.0-only
use crate::declarative::view_models::sketch::GuiSketchCurveFormat::{Centerline, Construction};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
pub(crate) fn sketch_format_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, entry) in format_entries(state).into_iter().enumerate() {
        draw_format_button(ui, (origin, index), entry, (state, icons), actions);
    }
}

type FormatEntry = (&'static str, GuiShellAction, crate::icons::IconGlyph, bool);

fn format_entries(state: &GuiCommandState) -> [FormatEntry; 3] {
    use crate::icons::IconGlyph as G;
    let sf = &state.sketch_formats;
    [
        sketch_entry(
            "Construction",
            Construction,
            G::Construction,
            sf.construction,
        ),
        sketch_entry("Centerline", Centerline, G::Centerline, sf.centerline),
        (
            "Center Point",
            GuiShellAction::ToggleCenterPointFormat,
            G::CenterPoint,
            state.center_point_format,
        ),
    ]
}

fn sketch_entry(
    label: &'static str,
    format: crate::declarative::view_models::sketch::GuiSketchCurveFormat,
    glyph: crate::icons::IconGlyph,
    active: bool,
) -> FormatEntry {
    (
        label,
        GuiShellAction::ToggleSketchFormat(format),
        glyph,
        active,
    )
}

fn draw_format_button(
    ui: &Ui,
    (origin, index): ([f32; 2], usize),
    (label, action, glyph, active): (&str, GuiShellAction, crate::icons::IconGlyph, bool),
    (state, icons): (&GuiCommandState, &crate::icons::GuiRibbonIcons),
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = format_cell(icons, index);
    icons.cursor(ui, origin, pos);
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = active.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    if icons.button(ui, label, glyph, size) && action.dispatchable(state) {
        actions.push(action);
    }
    drop(disabled);
}

fn format_cell(icons: &crate::icons::GuiRibbonIcons, index: usize) -> ([f32; 2], [f32; 2]) {
    if icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal {
        ([0., index as f32 * 22.], [108., 20.])
    } else {
        icons.appearance.cell(index)
    }
}
