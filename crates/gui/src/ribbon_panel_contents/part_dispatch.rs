// SPDX-License-Identifier: GPL-2.0-only
//! Part, surface, and 3D-sketch ribbon panel dispatch helpers.
use super::{NOT_PORTED, PanelDraw, analysis, freeform, muted, repair_panels, sketch3d};
use crate::GuiShellAction;
use crate::ribbon_panels::{RibbonPanel, RibbonPanelOwners};

pub(super) fn draw_command_cells(d: &mut PanelDraw<'_, '_>, entries: &[(&str, &'static str)]) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = d.owners.icons.appearance.cell(idx);
        d.owners.icons.cursor(d.ui, d.origin, pos);
        let action = GuiShellAction::Command(cmd);
        d.owners
            .icons
            .command_button(d.ui, label, action, d.state, size, d.actions);
    }
}

pub(super) fn draw_part_and_surface(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    match panel {
        RibbonPanel::PartPrimitives => draw_primitives(d),
        RibbonPanel::PartCreate => part_create_controls(d),
        RibbonPanel::PartModify => {
            crate::declarative::ribbon::part_modify::part_modify_controls(
                d.ui, d.origin, d.state, d.actions, d.owners,
            );
        }
        RibbonPanel::PartPattern => draw_part_pattern(d),
        RibbonPanel::PartWorkFeatures => draw_work_features(d),
        RibbonPanel::PartSimplification => draw_single_cmd(d, "Simplify", "Part.Simplify"),
        RibbonPanel::PartExplore => draw_single_cmd(d, "Shape Generator", "Part.ShapeGenerator"),
        RibbonPanel::PartSimulation | RibbonPanel::PartPrint => draw_unported_part(d, panel),
        other => return draw_freeform_and_surface(d, other),
    }
    true
}

fn draw_freeform_and_surface(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    let (ui, o, s, ic, a) = (d.ui, d.origin, d.state, d.owners.icons, &mut *d.actions);
    match panel {
        RibbonPanel::PartFreeform => muted::part_freeform_controls(ui, o, s, ic, a),
        RibbonPanel::FreeformCreate => freeform::freeform_create_controls(ui, o, s, ic, a),
        RibbonPanel::FreeformEdit => freeform::freeform_edit_controls(ui, o, s, ic, a),
        RibbonPanel::FreeformModify => freeform::freeform_modify_controls(ui, o, s, ic, a),
        RibbonPanel::FreeformTools => freeform::freeform_tools_controls(ui, o, s, ic, a),
        RibbonPanel::AdvancedSurfacing(p) => {
            crate::ribbon_advanced_surfacing::draw_panel_content(ui, p, o, s, ic, a)
        }
        RibbonPanel::PartSurface => repair_panels::part_surface(ui, o, s, ic, a),
        RibbonPanel::RepairTools => repair_panels::repair_tools(ui, o, s, ic, a),
        RibbonPanel::RepairModify => repair_panels::repair_modify(ui, o, s, ic, a),
        other => return analysis::draw_analysis_panel(d, other) || draw_sketch3d(d, other),
    }
    true
}

fn draw_sketch3d(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    let (ui, o, s, ic, a) = (d.ui, d.origin, d.state, d.owners.icons, &mut *d.actions);
    match panel {
        RibbonPanel::Sketch3DDraw => sketch3d::draw_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch3DModify => sketch3d::modify_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch3DPattern => sketch3d::pattern_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch3DConstrain => sketch3d::constrain_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch3DInsert => sketch3d::insert_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch3DFormat => sketch3d::format_controls(ui, o, s, ic, a),
        _ => return false,
    }
    true
}

fn draw_primitives(d: &mut PanelDraw<'_, '_>) {
    let entries = [
        ("Box", None),
        ("Cylinder", None),
        ("Sphere", None),
        ("Torus", None),
    ];
    muted::muted_icon_commands(d.ui, d.origin, d.owners.icons, &entries, false);
}

fn draw_part_pattern(d: &mut PanelDraw<'_, '_>) {
    draw_command_cells(
        d,
        &[
            ("Rectangular", "Pattern.Rectangular"),
            ("Circular", "Pattern.Circular"),
            ("Mirror", "Pattern.Mirror"),
            ("Sketch Driven", "Pattern.SketchDriven"),
        ],
    );
}

fn draw_single_cmd(d: &mut PanelDraw<'_, '_>, label: &str, cmd: &'static str) {
    let size = d.owners.icons.appearance.single_cell();
    let action = GuiShellAction::Command(cmd);
    d.owners
        .icons
        .command_button(d.ui, label, action, d.state, size, d.actions);
}

fn draw_unported_part(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) {
    let (label, glyph) = if panel == RibbonPanel::PartSimulation {
        ("Stress Analysis", crate::icons::IconGlyph::Dimension)
    } else {
        ("Export STL", crate::icons::IconGlyph::Print)
    };
    let size = d.owners.icons.appearance.single_cell();
    muted::muted_command(
        d.ui,
        label,
        NOT_PORTED,
        d.owners.icons,
        Some(glyph),
        false,
        size,
    );
}

fn draw_work_features(d: &mut PanelDraw<'_, '_>) {
    let (pos, _) = d.owners.icons.appearance.cell(0);
    d.owners.icons.cursor(d.ui, d.origin, pos);
    let p = RibbonPanel::PartWorkFeatures;
    crate::ribbon_panels::builtin::draw(d.ui, p, d.state, d.owners, d.actions, false);
    draw_work_axis_and_point(d);
    draw_ucs_button(d);
}

fn draw_work_axis_and_point(d: &mut PanelDraw<'_, '_>) {
    let (axis_pos, axis_size) = plane_neighbor(d.owners, d.state, 0);
    d.owners.icons.cursor(d.ui, d.origin, axis_pos);
    crate::ribbon_axis_group::draw(d.ui, d.state, d.owners.icons, d.actions, axis_size);
    let (pt_pos, pt_size) = plane_neighbor(d.owners, d.state, 1);
    d.owners.icons.cursor(d.ui, d.origin, pt_pos);
    let action = GuiShellAction::Command("Work.Point");
    d.owners
        .icons
        .command_button(d.ui, "Point", action, d.state, pt_size, d.actions);
}

fn plane_neighbor(
    owners: &RibbonPanelOwners<'_>,
    state: &crate::GuiCommandState,
    slot: usize,
) -> ([f32; 2], [f32; 2]) {
    crate::ribbon_panels::builtin::plane_neighbor_cell(
        owners.icons,
        state,
        owners.customization,
        slot,
    )
}

fn draw_ucs_button(d: &mut PanelDraw<'_, '_>) {
    let (pos, size) = plane_neighbor(d.owners, d.state, 2);
    d.owners.icons.cursor(d.ui, d.origin, pos);
    let ucs_action = GuiShellAction::Command("Work.UCS");
    let muted = d.ui.begin_disabled(!ucs_action.enabled(d.state));
    let glyph = crate::icons::IconGlyph::WorkCoordinateSystem;
    let chosen = d.owners.icons.button(d.ui, "UCS", glyph, size);
    drop(muted);
    crate::declarative::disabled_reason::explain(d.ui, &ucs_action, d.state);
    if chosen {
        d.actions.push(ucs_action);
    }
}

/// Extrude starts a sketch when needed, or opens the profile dialog.
fn part_create_controls(d: &mut PanelDraw<'_, '_>) {
    draw_extrude_button(d);
    for (index, label, cmd) in [
        (1, "Revolve", "Create.Revolve"),
        (2, "Sweep", "Create.Sweep"),
        (3, "Loft", "Create.Loft"),
    ] {
        let (pos, size) = d.owners.icons.appearance.cell(index);
        d.owners.icons.cursor(d.ui, d.origin, pos);
        let action = GuiShellAction::Command(cmd);
        d.owners
            .icons
            .command_button(d.ui, label, action, d.state, size, d.actions);
        d.owners
            .quick_access
            .ribbon_command_menu(d.ui, label, true, d.state);
    }
}

fn draw_extrude_button(d: &mut PanelDraw<'_, '_>) {
    use crate::application::quick_access_toolbar::{EXTRUDE, extrude_can_start};
    let (pos, size) = d.owners.icons.appearance.cell(0);
    d.owners.icons.cursor(d.ui, d.origin, pos);
    let can_start = extrude_can_start(d.state);
    draw_extrude_face(d, size, can_start);
    if !can_start {
        use crate::declarative::disabled_reason::{reason, show};
        show(d.ui, reason(&GuiShellAction::OpenExtrude, d.state));
    }
    d.owners
        .quick_access
        .ribbon_command_menu(d.ui, EXTRUDE, true, d.state);
}

fn draw_extrude_face(d: &mut PanelDraw<'_, '_>, size: [f32; 2], can_start: bool) {
    use crate::application::quick_access_toolbar::EXTRUDE;
    let _muted = d.ui.begin_disabled(!can_start);
    if d.owners
        .icons
        .button(d.ui, EXTRUDE, crate::icons::IconGlyph::Extrude, size)
    {
        d.actions.push(GuiShellAction::OpenExtrude);
    }
    if d.owners.tips.extrude {
        crate::ribbon_key_tips::badge(d.ui, "EX");
    }
}
