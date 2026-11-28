// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon panel buttons for Part Surface and Repair Environment panels.
use super::*;

pub(super) fn part_surface(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in [
        (
            "Boundary Patch",
            GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::Open),
        ),
        (
            "Extend",
            GuiShellAction::ExtendSurface(crate::GuiExtendSurfaceAction::Open),
        ),
        (
            "Replace Face",
            GuiShellAction::ReplaceFace(crate::GuiReplaceFaceAction::Open),
        ),
        (
            "Ruled Surface",
            GuiShellAction::RuledSurface(crate::GuiRuledSurfaceAction::Open),
        ),
        (
            "Stitch",
            GuiShellAction::Stitch(crate::GuiStitchAction::Open),
        ),
        (
            "Trim",
            GuiShellAction::SurfaceTrim(crate::GuiSurfaceTrimAction::Open),
        ),
        (
            "Sculpt",
            GuiShellAction::Sculpt(crate::GuiSculptAction::Open),
        ),
        (
            "Fit Mesh Face",
            GuiShellAction::FitMeshFace(crate::GuiFitMeshFaceAction::Open),
        ),
        (
            "Repair Bodies",
            GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::Open),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = owners.icons.appearance.cell(index);
        owners.icons.cursor(ui, origin, position);
        owners
            .icons
            .command_button(ui, label, action, state, size, actions);
    }
}

pub(super) fn repair_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    repair_ribbon_commands(
        ui,
        origin,
        state,
        icons,
        actions,
        &[
            ("Find Errors", crate::GuiRepairToolKind::FindErrors),
            ("Heal Errors", crate::GuiRepairToolKind::HealErrors),
            ("Unstitch", crate::GuiRepairToolKind::Unstitch),
            ("Stitch", crate::GuiRepairToolKind::Stitch),
            (
                "Transfer Surface",
                crate::GuiRepairToolKind::TransferSurface,
            ),
            ("Reverse Normal", crate::GuiRepairToolKind::ReverseNormal),
        ],
    );
}

pub(super) fn repair_modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    repair_ribbon_commands(
        ui,
        origin,
        state,
        icons,
        actions,
        &[
            ("Edit Regions", crate::GuiRepairToolKind::EditRegions),
            ("Extract Loop", crate::GuiRepairToolKind::ExtractLoop),
            ("Intersect Face", crate::GuiRepairToolKind::IntersectFace),
            ("Boundary Trim", crate::GuiRepairToolKind::BoundaryTrim),
            ("Extend Faces", crate::GuiRepairToolKind::ExtendFaces),
            ("Boundary Patch", crate::GuiRepairToolKind::BoundaryPatch),
        ],
    );
}

fn repair_ribbon_commands(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    items: &[(&'static str, crate::GuiRepairToolKind)],
) {
    for (index, &(label, tool)) in items.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let action = GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::OpenTool(tool));
        crate::chrome::command_control(ui, label, action, state, actions, || {
            icons.button(ui, label, crate::icons::IconGlyph::RepairBodies, size)
        });
    }
}
