// SPDX-License-Identifier: GPL-2.0-only
//! Part Surface and Repair Bodies ribbon panel controls.
use super::*;

pub(super) fn part_surface(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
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

pub(super) fn repair_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
        ("Find Errors", "Repair.FindErrors"),
        ("Heal Errors", "Repair.HealErrors"),
        ("Finish Repair", "Repair.Finish"),
    ];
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

pub(super) fn repair_modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
        ("Stitch", "Repair.Stitch"),
        ("Reverse Normal", "Repair.ReverseNormal"),
        ("Intersect Faces", "Repair.IntersectFaces"),
    ];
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
