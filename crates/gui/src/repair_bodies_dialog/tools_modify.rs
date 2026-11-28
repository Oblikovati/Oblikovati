// SPDX-License-Identifier: GPL-2.0-only
//! Secondary Repair environment tool dialogs (`Edit Regions`, `Extract Loop`, `Intersect Face`,
//! `Boundary Trim`, `Extend Faces`, `Boundary Patch`, #3918).
use super::tools::{RepairToolLocalState, mode_button};
use super::types::{
    GuiRepairBodiesAction, GuiRepairEnvironmentState, GuiRepairIntersectMethod,
    GuiRepairIntersectTarget,
};
use crate::{GuiShellAction, widget_abi};
use imgui::Ui;

pub(super) fn draw_edit_regions(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    ui.text("Regions");
    let _ = widget_abi::button(ui, "Select Regions", [160.0, 0.0]);
    draw_disabled_ok_apply_cancel(ui, actions);
}

pub(super) fn draw_extract_loop(
    ui: &Ui,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Loop");
    let _ = widget_abi::button(ui, "Select Loop", [160.0, 0.0]);
    ui.checkbox("Delete Wires", &mut local.extract_delete_wires);
    draw_disabled_ok_apply_cancel(ui, actions);
}

pub(super) fn draw_intersect_face(
    ui: &Ui,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Target");
    if mode_button(
        ui,
        "Face",
        local.intersect_target == GuiRepairIntersectTarget::Face,
    ) {
        local.intersect_target = GuiRepairIntersectTarget::Face;
    }
    ui.same_line();
    if mode_button(
        ui,
        "Body",
        local.intersect_target == GuiRepairIntersectTarget::Body,
    ) {
        local.intersect_target = GuiRepairIntersectTarget::Body;
    }
    ui.text("Method");
    if mode_button(
        ui,
        "Trim",
        local.intersect_method == GuiRepairIntersectMethod::Trim,
    ) {
        local.intersect_method = GuiRepairIntersectMethod::Trim;
    }
    ui.same_line();
    if mode_button(
        ui,
        "Split",
        local.intersect_method == GuiRepairIntersectMethod::Split,
    ) {
        local.intersect_method = GuiRepairIntersectMethod::Split;
    }
    draw_disabled_ok_apply_cancel(ui, actions);
}

pub(super) fn draw_boundary_trim(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    ui.text("Cutting Edges (Active)");
    let _ = widget_abi::button(ui, "Cutting Edges", [160.0, 0.0]);
    {
        let _d = ui.begin_disabled(true);
        ui.text("Face or Loop");
        let _ = widget_abi::button(ui, "Face or Loop", [160.0, 0.0]);
    }
    draw_disabled_ok_apply_cancel(ui, actions);
}

pub(super) fn draw_extend_faces(
    ui: &Ui,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Edges");
    let _ = widget_abi::button(ui, "Select Edges", [160.0, 0.0]);
    ui.text("Distance");
    ui.set_next_item_width(140.0);
    ui.input_text("##repair-extend-distance", &mut local.extend_distance)
        .build();
    draw_disabled_ok_apply_cancel(ui, actions);
}

pub(super) fn draw_boundary_patch(
    ui: &Ui,
    env: &GuiRepairEnvironmentState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Boundary Edges");
    if env.patch_edges.is_empty() {
        ui.text_disabled("Select boundary edges");
    } else {
        for idx in 0..env.patch_edges.len() {
            ui.bullet_text(format!("Edge {}", idx + 1));
        }
    }
    let mut auto_chain = env.patch_auto_edge_chain;
    if ui.checkbox("Automatic Edge Chain", &mut auto_chain) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::PatchSetAutoEdgeChain(auto_chain),
        ));
    }
    ui.separator();
    let ready = env.patch_edges.len() >= 2 && env.patch_preview_active;
    {
        let _d = ui.begin_disabled(!ready);
        if widget_abi::button(ui, "OK", [72.0, 0.0]) && ready {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::PatchCancel,
            ));
        }
        ui.same_line();
        if widget_abi::button(ui, "Apply", [72.0, 0.0]) && ready {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::PatchCancel,
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [72.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::PatchCancel,
        ));
    }
}

fn draw_disabled_ok_apply_cancel(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    ui.separator();
    {
        let _d = ui.begin_disabled(true);
        let _ = widget_abi::button(ui, "OK", [72.0, 0.0]);
        ui.same_line();
        let _ = widget_abi::button(ui, "Apply", [72.0, 0.0]);
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [72.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}
