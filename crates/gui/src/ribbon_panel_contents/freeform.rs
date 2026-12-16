// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Freeform environment ribbon panel controls.
use super::*;

fn draw_freeform_grid(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx);
        icons.cursor(ui, origin, pos);
        icons.command_button(
            ui,
            label,
            GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
    }
}

pub(super) fn freeform_edit_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(
        ui,
        origin,
        state,
        icons,
        &[
            ("Edit Form", "Freeform.EditForm"),
            ("Insert Edge", "Freeform.InsertEdge"),
            ("Subdivide", "Freeform.Subdivide"),
            ("Merge Edges", "Freeform.MergeEdges"),
            ("Bridge", "Freeform.Bridge"),
            ("Crease Edges", "Freeform.Crease"),
            ("Weld Vertices", "Freeform.WeldVertices"),
            ("Match Edge", "Freeform.MatchEdge"),
            ("Make Uniform", "Freeform.MakeUniform"),
            ("Align Form", "Freeform.AlignForm"),
            ("Flatten", "Freeform.Flatten"),
            ("Thicken", "Freeform.Thicken"),
        ],
        actions,
    );
}

pub(super) fn freeform_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(
        ui,
        origin,
        state,
        icons,
        &[
            ("Symmetry", "Freeform.Symmetry"),
            ("Mirror", "Freeform.Mirror"),
            ("Toggle Smooth", "Freeform.ToggleSmooth"),
        ],
        actions,
    );
}

pub(super) fn freeform_tools_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(
        ui,
        origin,
        state,
        icons,
        &[
            ("Convert to NURBS", "Freeform.ConvertToNurbs"),
            ("Finish Freeform", "Freeform.Finish"),
        ],
        actions,
    );
}
