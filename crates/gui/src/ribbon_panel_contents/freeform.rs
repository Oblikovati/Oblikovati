// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Freeform environment ribbon panel controls.
use super::*;
use crate::ribbon_command_layout::RibbonAppearance;

const FREEFORM_CREATE_ENTRIES: &[(&str, &str)] = &[
    ("Box", "Freeform.Box"),
    ("Plane", "Freeform.Plane"),
    ("Cylinder", "Freeform.Cylinder"),
    ("Sphere", "Freeform.Sphere"),
    ("Torus", "Freeform.Torus"),
    ("Quadball", "Freeform.QuadBall"),
    ("Face", "Freeform.Face"),
    ("Convert", "Freeform.Convert"),
];

const FREEFORM_EDIT_ENTRIES: &[(&str, &str)] = &[
    ("Edit Form", "Freeform.EditForm"),
    ("Insert Edge", "Freeform.InsertEdge"),
    ("Add Distance", "Freeform.AddDistance"),
    ("Subdivide", "Freeform.Subdivide"),
    ("Merge Edges", "Freeform.MergeEdges"),
    ("Bridge", "Freeform.Bridge"),
    ("Crease Edges", "Freeform.Crease"),
    ("Uncrease Edges", "Freeform.Uncrease"),
    ("Weld Vertices", "Freeform.WeldVertices"),
    ("Match Edge", "Freeform.MatchEdge"),
    ("Make Uniform", "Freeform.MakeUniform"),
    ("Align Form", "Freeform.AlignForm"),
    ("Flatten", "Freeform.Flatten"),
    ("Thicken", "Freeform.Thicken"),
];

fn freeform_cell(icons: &crate::icons::GuiRibbonIcons, idx: usize) -> ([f32; 2], [f32; 2]) {
    if icons.appearance != RibbonAppearance::Normal {
        return icons.appearance.cell(idx);
    }
    let pos = [(idx / 3) as f32 * 90., (idx % 3) as f32 * 22.];
    (pos, [86., 20.])
}

fn draw_freeform_grid(
    (ui, origin, state, icons): (
        &Ui,
        [f32; 2],
        &GuiCommandState,
        &crate::icons::GuiRibbonIcons,
    ),
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = freeform_cell(icons, idx);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(ui, label, act, state, size, actions);
    }
}

pub(super) fn freeform_create_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid((ui, origin, state, icons), FREEFORM_CREATE_ENTRIES, actions);
}

pub(super) fn freeform_edit_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid((ui, origin, state, icons), FREEFORM_EDIT_ENTRIES, actions);
}

pub(super) fn freeform_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(
        (ui, origin, state, icons),
        &[
            ("Symmetry", "Freeform.Symmetry"),
            ("Mirror", "Freeform.Mirror"),
        ],
        actions,
    );
    draw_freeform_toggles(ui, origin, state, icons, actions);
}

fn freeform_toggles(state: &GuiCommandState) -> [(&'static str, &'static str, bool); 3] {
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
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (offset, (label, cmd, checked)) in freeform_toggles(state).into_iter().enumerate() {
        let (pos, size) = freeform_cell(icons, 2 + offset);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_toggle_button(ui, (label, act), (state, size, checked), actions);
    }
}

pub(super) fn freeform_tools_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_freeform_grid(
        (ui, origin, state, icons),
        &[("Convert to NURBS", "Freeform.ConvertToNurbs")],
        actions,
    );
}
