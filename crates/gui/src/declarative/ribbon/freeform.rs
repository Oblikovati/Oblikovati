// SPDX-License-Identifier: GPL-2.0-only
//! Declarative contextual Freeform environment ribbon panels (#4432).

use crate::icons::GuiRibbonIcons;
use crate::ribbon_command_layout::RibbonAppearance;
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const FREEFORM_CREATE_ENTRIES: &[(&str, &str)] = &[
    ("Box", "Freeform.Box"),
    ("Plane", "Freeform.Plane"),
    ("Cylinder", "Freeform.Cylinder"),
    ("Sphere", "Freeform.Sphere"),
    ("Torus", "Freeform.Torus"),
    ("Quadball", "Freeform.QuadBall"),
    ("Face", "Freeform.Face"),
    ("Convert", "Freeform.Convert"),
];

pub(crate) const FREEFORM_EDIT_ENTRIES: &[(&str, &str)] = &[
    ("Edit Form", "Freeform.EditForm"),
    ("Insert Edge", "Freeform.InsertEdge"),
    ("Add Distance", "Freeform.AddDistance"),
    ("Subdivide", "Freeform.Subdivide"),
    ("Merge Edges", "Freeform.MergeEdges"),
    ("Bridge", "Freeform.Bridge"),
    ("Crease Edges", "Freeform.Crease"),
    ("Uncrease Edges", "Freeform.Uncrease"),
    ("Modify Crease", "Freeform.ModifyCrease"),
    ("Weld Vertices", "Freeform.WeldVertices"),
    ("Match Edge", "Freeform.MatchEdge"),
    ("Make Uniform", "Freeform.MakeUniform"),
    ("Align Form", "Freeform.AlignForm"),
    ("Flatten", "Freeform.Flatten"),
    ("Thicken", "Freeform.Thicken"),
    ("Check Model", "Surface.SubdivCheckModel"),
];

pub(crate) const FREEFORM_MODIFY_ENTRIES: &[(&str, &str)] = &[
    ("Symmetry", "Freeform.Symmetry"),
    ("Mirror", "Freeform.Mirror"),
];

pub(crate) const FREEFORM_TOOLS_ENTRIES: &[(&str, &str)] =
    &[("Convert to NURBS", "Freeform.ConvertToNurbs")];

pub(crate) fn freeform_cell(appearance: RibbonAppearance, idx: usize) -> ([f32; 2], [f32; 2]) {
    if appearance != RibbonAppearance::Normal {
        return appearance.cell(idx);
    }
    let pos = [(idx / 3) as f32 * 90., (idx % 3) as f32 * 22.];
    (pos, [86., 20.])
}

fn draw_freeform_grid(
    (ui, origin, state, icons): (&Ui, [f32; 2], &GuiCommandState, &GuiRibbonIcons),
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = freeform_cell(icons.appearance, idx);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(ui, label, act, state, size, actions);
    }
}

pub(crate) fn draw_freeform_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    panel: RibbonPanel,
) -> bool {
    let ctx = (ui, origin, state, icons);
    match panel {
        RibbonPanel::FreeformCreate => draw_freeform_grid(ctx, FREEFORM_CREATE_ENTRIES, actions),
        RibbonPanel::FreeformEdit => draw_freeform_grid(ctx, FREEFORM_EDIT_ENTRIES, actions),
        RibbonPanel::FreeformModify => draw_freeform_modify(ctx, actions),
        RibbonPanel::FreeformTools => draw_freeform_grid(ctx, FREEFORM_TOOLS_ENTRIES, actions),
        _ => return false,
    }
    true
}

fn draw_freeform_modify(
    ctx: (&Ui, [f32; 2], &GuiCommandState, &GuiRibbonIcons),
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(ctx, FREEFORM_MODIFY_ENTRIES, actions);
    draw_freeform_toggles(ctx.0, ctx.1, ctx.2, ctx.3, actions);
}

pub(crate) fn freeform_toggles(state: &GuiCommandState) -> [(&'static str, &'static str, bool); 3] {
    let d = state.freeform_display;
    [
        ("Select Through", "Freeform.SelectThrough", d.select_through),
        ("Toggle Smooth", "Freeform.ToggleSmooth", d.smooth),
        (
            "Toggle Translucent",
            "Freeform.ToggleTranslucent",
            d.translucent,
        ),
    ]
}

fn draw_freeform_toggles(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (offset, (label, cmd, checked)) in freeform_toggles(state).into_iter().enumerate() {
        let (pos, size) = freeform_cell(icons.appearance, 2 + offset);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_toggle_button(ui, (label, act), (state, size, checked), actions);
    }
}

#[cfg(test)]
#[path = "freeform_tests.rs"]
mod tests;
