// SPDX-License-Identifier: GPL-2.0-only
//! Part Surface and Repair Bodies ribbon panel controls.
use super::*;

const PART_SURFACE_ENTRIES: &[(&str, &str)] = &[
    ("Stitch", "Surface.Stitch"),
    ("Patch", "Surface.BoundaryPatch"),
    ("Ruled Surface", "Surface.RuledSurface"),
    ("Trim", "Surface.Trim"),
    ("Extend", "Surface.Extend"),
    ("Sculpt", "Surface.Sculpt"),
    ("Replace Face", "Surface.ReplaceFace"),
    ("Delete Face", "Modify.DeleteFace"),
    ("Thicken/Offset", "Modify.Thicken"),
];

const REPAIR_TOOLS_ENTRIES: &[(&str, &str)] = &[
    ("Find Errors", "Repair.FindErrors"),
    ("Heal Errors", "Repair.HealErrors"),
    ("Finish Repair", "Repair.Finish"),
];

const REPAIR_MODIFY_ENTRIES: &[(&str, &str)] = &[
    ("Stitch", "Repair.Stitch"),
    ("Reverse Normal", "Repair.ReverseNormal"),
    ("Intersect Faces", "Repair.IntersectFaces"),
];

fn draw_entries(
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
        let (pos, size) = icons.appearance.cell(idx);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(ui, label, act, state, size, actions);
    }
}

pub(super) fn part_surface(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_entries((ui, origin, state, icons), PART_SURFACE_ENTRIES, actions);
}

pub(super) fn repair_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_entries((ui, origin, state, icons), REPAIR_TOOLS_ENTRIES, actions);
}

pub(super) fn repair_modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_entries((ui, origin, state, icons), REPAIR_MODIFY_ENTRIES, actions);
}
