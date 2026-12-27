// SPDX-License-Identifier: GPL-2.0-only
//! Shared layout for unavailable ribbon commands.
use super::NOT_PORTED;
use crate::accessible_controls::AccessibleControls;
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
        crate::GuiShellAction::Command("Sketch.InsertImage"),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 1);
    icons.command_button(
        ui,
        "Points",
        crate::GuiShellAction::Command("Sketch.ImportPoints"),
        state,
        size,
        actions,
    );
    if ui.is_item_hovered() {
        ui.tip_text("Import Points\nCreates sketch points, lines, or a spline from a spreadsheet.");
    }
    let size = muted_command_position(ui, origin, icons, 2);
    icons.command_button(
        ui,
        "ACAD",
        crate::GuiShellAction::Command("Sketch.InsertAcad"),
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
        crate::GuiShellAction::Command("Create.Derive"),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 1);
    icons.command_button(
        ui,
        "Feature",
        crate::GuiShellAction::Command("Manage.ContentCenter"),
        state,
        size,
        actions,
    );
    let size = muted_command_position(ui, origin, icons, 2);
    icons.command_button(
        ui,
        "Insert iFeature",
        crate::GuiShellAction::Command("Manage.InsertIFeature"),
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
        crate::GuiShellAction::Command("Create.Import"),
        state,
        size,
        actions,
    );
}
/// These commands come after the grid of the main panel, including the optional Move Bodies.
const COMPACT_MODIFY_COMMANDS: [(usize, &str, &str); 3] = [
    (5, "Slot", "Modify.Slot"),
    (6, "Draft", "Modify.Draft"),
    (7, "Thread", "Modify.Thread"),
];

/// A side pane has no area for additional commands, thus it shows them after the main commands.
/// For example, the left-docked Modify pane starts Draft.
pub(crate) fn compact_modify_commands(
    ui: &Ui,
    origin: [f32; 2],
    (icons, large_shell): (&crate::icons::GuiRibbonIcons, bool),
    state: &crate::GuiCommandState,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    for (slot, label, command) in COMPACT_MODIFY_COMMANDS {
        let size = muted_command_position(ui, origin, icons, slot + usize::from(large_shell));
        let action = crate::GuiShellAction::Command(command);
        icons.command_button(ui, label, action, state, size, actions);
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
        .map(|&(slot, ..)| {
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
pub(crate) fn muted_command_position(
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
        ui.tip_text(reason);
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
    for (index, (label, cmd)) in [
        ("Box", "Freeform.Box"),
        ("Sphere", "Freeform.Sphere"),
        ("Cylinder", "Freeform.Cylinder"),
        ("Torus", "Freeform.Torus"),
        ("Quadball", "Freeform.Quadball"),
        ("Plane", "Freeform.Plane"),
        ("Face", "Freeform.Face"),
        ("Convert", "Freeform.Convert"),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(
            ui,
            label,
            crate::GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
    }
}
