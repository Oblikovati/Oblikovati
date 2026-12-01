// SPDX-License-Identifier: GPL-2.0-only
//! Shared layout for unavailable ribbon commands.
use super::NOT_PORTED;
use imgui::Ui;

pub(super) fn sketch_insert_commands(
    ui: &Ui,
    origin: [f32; 2],
    state: &crate::GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    let size = muted_command_position(ui, origin, icons, 0);
    icons.command_button(
        ui,
        "Image",
        crate::GuiShellAction::SketchImage(crate::GuiSketchImageAction::Start),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 1);
    icons.command_button(
        ui,
        "Points",
        crate::GuiShellAction::SketchPointsImport(crate::GuiSketchPointsImportAction::Open),
        state,
        size,
        actions,
    );
    if ui.is_item_hovered() {
        ui.tooltip_text(
            "Import Points\nCreates sketch points, lines, or a spline from a spreadsheet.",
        );
    }
    let size = muted_command_position(ui, origin, icons, 2);
    icons.command_button(
        ui,
        "ACAD",
        crate::GuiShellAction::SketchAcadImport(crate::GuiSketchAcadImportAction::Open),
        state,
        size,
        actions,
    );
}
pub(super) fn manage_insert_commands(
    ui: &Ui,
    origin: [f32; 2],
    state: &crate::GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    use crate::icons::IconGlyph;
    let size = muted_command_position(ui, origin, icons, 0);
    icons.command_button(
        ui,
        "Derive",
        crate::GuiShellAction::Derive(crate::GuiDeriveAction::Open),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 1);
    icons.command_button(
        ui,
        "Feature",
        crate::GuiShellAction::ContentCenterFeature(crate::GuiContentCenterAction::Open),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 2);
    icons.command_button(
        ui,
        "Insert iFeature",
        crate::GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 3);
    muted_command(
        ui,
        "Insert Object",
        NOT_PORTED,
        icons,
        Some(IconGlyph::InsertModel),
        false,
        size,
    );
    let size = muted_command_position(ui, origin, icons, 4);
    icons.command_button(
        ui,
        "Import",
        crate::GuiShellAction::Import(crate::GuiImportAction::Open),
        state,
        size,
        actions,
    );
}
pub(super) fn part_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &crate::GuiCommandState,
    actions: &mut Vec<crate::GuiShellAction>,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let large_shell = crate::shell_ribbon::large_in_main(owners.customization);
    use crate::icons::IconGlyph;
    let size = muted_command_position(ui, origin, icons, 0);
    let action = crate::GuiShellAction::Hole(crate::GuiHoleAction::Open);
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    if icons.button(ui, "Hole", IconGlyph::Hole, size) {
        actions.push(action);
    }
    drop(disabled);
    if owners.hole_tip {
        crate::ribbon_key_tips::badge(ui, "HO");
    }
    let size = muted_command_position(ui, origin, icons, 1);
    let action = crate::GuiShellAction::OpenFillet;
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    if icons.button(ui, "Fillet", IconGlyph::Fillet, size) {
        actions.push(action);
    }
    drop(disabled);
    let size = muted_command_position(ui, origin, icons, if large_shell { 4 } else { 2 });
    let action = crate::GuiShellAction::OpenChamfer;
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    if icons.button(ui, "Chamfer", IconGlyph::Chamfer, size) {
        actions.push(action);
    }
    drop(disabled);
    if !crate::shell_ribbon::is_expanded(owners.customization) {
        let size = if large_shell {
            let (position, _) = icons.appearance.cell(2);
            icons.cursor(ui, origin, position);
            icons.appearance.single_cell()
        } else {
            muted_command_position(ui, origin, icons, 3)
        };
        let quick_access = &mut *owners.quick_access;
        let right = owners.customization.builtin_draw_with_shortcut(
            ui,
            crate::shell_ribbon::ID,
            || {
                icons.command_button(
                    ui,
                    crate::shell_ribbon::LABEL,
                    crate::GuiShellAction::OpenShellFeature,
                    state,
                    size,
                    actions,
                );
            },
            || quick_access.add_shortcut_menu_item(ui, crate::shell_ribbon::LABEL, true, state),
        );
        quick_access.command_took_right_click |= right;
    }
    if crate::move_body_ribbon::is_main(owners.customization) {
        let size = muted_command_position(ui, origin, icons, 4 + usize::from(large_shell));
        crate::move_body_ribbon::main_button(
            ui,
            size,
            state,
            actions,
            icons,
            owners.customization,
            owners.quick_access,
        );
    }
}
// Put these unavailable commands after the existing grid, including optional Move Bodies.
const COMPACT_MODIFY_COMMANDS: [(usize, &str); 3] = [(5, "Slot"), (6, "Draft"), (7, "Thread")];

/// Show available names in the side pane without enabling unported commands.
/// For example, the left-docked Modify pane lists a disabled Draft button.
pub(crate) fn compact_modify_commands(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    large_shell: bool,
) {
    for (slot, label) in COMPACT_MODIFY_COMMANDS {
        let size = muted_command_position(ui, origin, icons, slot + usize::from(large_shell));
        muted_command(ui, label, NOT_PORTED, icons, None, false, size);
    }
}

/// Reserve the outermost command on its first frame.
/// For example, Normal appearance reserves all four columns of the side pane.
pub(crate) fn compact_modify_width(
    appearance: crate::ribbon_command_layout::RibbonAppearance,
    large_shell: bool,
) -> f32 {
    COMPACT_MODIFY_COMMANDS
        .iter()
        .map(|&(slot, _)| {
            let (position, size) = appearance.cell(slot + usize::from(large_shell));
            position[0] + size[0]
        })
        .fold(0., f32::max)
}

pub(super) fn muted_icon_commands(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    commands: &[(&str, Option<crate::icons::IconGlyph>)],
    hole_tip: bool,
) {
    for (index, (label, glyph)) in commands.iter().enumerate() {
        let size = muted_command_position(ui, origin, icons, index);
        muted_command(
            ui,
            label,
            NOT_PORTED,
            icons,
            *glyph,
            hole_tip && *label == "Hole",
            size,
        );
    }
}
fn muted_command_position(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    index: usize,
) -> [f32; 2] {
    let (position, size) = icons.appearance.cell(index);
    icons.cursor(ui, origin, position);
    size
}
pub(super) fn muted_command(
    ui: &Ui,
    label: &str,
    reason: &str,
    icons: &crate::icons::GuiRibbonIcons,
    icon: Option<crate::icons::IconGlyph>,
    hole_tip: bool,
    size: [f32; 2],
) {
    let disabled = ui.begin_disabled(true);
    match icon {
        Some(glyph) => icons.button(ui, label, glyph, size),
        None => crate::widget_abi::button(ui, label, icons.cell(size)),
    };
    drop(disabled);
    if hole_tip {
        crate::ribbon_key_tips::badge(ui, "HO");
    }
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(reason);
    }
}

pub(crate) const FLOATING_NOTES_WIDTH: f32 = 156.;
pub(crate) const FLOATING_NOTES_HEIGHT: f32 = 64.;

/// List the unavailable note commands in the floating pane.
pub(crate) fn floating_notes(ui: &Ui, icons: &crate::icons::GuiRibbonIcons) {
    for (index, label) in ["Leader Text", "General Note", "General Profile Note"]
        .into_iter()
        .enumerate()
    {
        icons.cursor(ui, [0.; 2], [0., index as f32 * 22.]);
        muted_command(
            ui,
            label,
            NOT_PORTED,
            icons,
            None,
            false,
            [FLOATING_NOTES_WIDTH, 20.],
        );
    }
}

pub(super) fn part_freeform_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &crate::GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    for (index, (label, action)) in [
        (
            "Box",
            crate::GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open),
        ),
        (
            "Sphere",
            crate::GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open),
        ),
        (
            "Cylinder",
            crate::GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open),
        ),
        (
            "Torus",
            crate::GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open),
        ),
        (
            "Quadball",
            crate::GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open),
        ),
        (
            "Plane",
            crate::GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open),
        ),
        (
            "Face",
            crate::GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open),
        ),
        (
            "Convert",
            crate::GuiShellAction::Freeform(crate::GuiFreeformAction::Convert(
                crate::GuiFreeformConvertAction::Open,
            )),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}
