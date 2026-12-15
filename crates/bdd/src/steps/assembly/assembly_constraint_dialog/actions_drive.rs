// SPDX-License-Identifier: GPL-2.0-only
//! Drive, Modify, Recover, browser context-menu ops, and setup builders for `assembly-constraint-dialog`.

use super::{
    actions::type_into_widget,
    state::{require_constraint_by_kind, require_last_constraint},
    wire_ops::{commit_constraint_wire, redo_wire, solve_and_refresh_wire, undo_wire},
};
use crate::{
    steps::assembly::helpers::{click_widget_live, right_click_widget_live, wait_for_widget},
    world::BddWorld,
};

pub(super) fn create_origin_constraint(
    world: &mut BddWorld,
    kind: &str,
    solution: u8,
    plane: &str,
    offset_mm: f64,
) -> u64 {
    commit_constraint_wire(world, kind, solution, offset_mm, plane, plane, "")
}

pub(super) fn create_face_angle(
    world: &mut BddWorld,
    solution: u8,
    angle_deg: f64,
    third_edge: Option<&str>,
) -> u64 {
    commit_constraint_wire(
        world,
        "Angle",
        solution,
        angle_deg,
        "Face:1",
        "Face:2",
        third_edge.unwrap_or("EdgeX"),
    )
}

pub(super) fn seed_inconsistent_transitional(world: &mut BddWorld) -> u64 {
    commit_constraint_wire(world, "Transitional", 0, 0.0, "Curved:1", "Curved:2", "")
}

fn open_relationship_context_menu(world: &mut BddWorld, name: &str) {
    right_click_widget_live(world, name);
}

pub(super) fn open_last_context_menu(world: &mut BddWorld) {
    let name = require_last_constraint(world).name;
    open_relationship_context_menu(world, &name);
}

pub(super) fn click_context_item_for(world: &mut BddWorld, kind: &str, item: &str) {
    let name = require_constraint_by_kind(world, kind).name;
    open_relationship_context_menu(world, &name);
    click_widget_live(world, item);
    solve_and_refresh_wire(world);
}

pub(super) fn click_context_item_last(world: &mut BddWorld, item: &str) {
    open_last_context_menu(world);
    click_widget_live(world, item);
    solve_and_refresh_wire(world);
}

pub(super) fn toggle_suppress_last(world: &mut BddWorld) {
    click_context_item_last(world, "Suppress");
}

pub(super) fn toggle_lock_rotation_last(world: &mut BddWorld) {
    click_context_item_last(world, "Lock Rotation");
}

pub(super) fn toggle_visibility_last(world: &mut BddWorld) {
    click_context_item_last(world, "Visibility");
}

pub(super) fn repeat_constraint_last(world: &mut BddWorld) {
    click_context_item_last(world, "Repeat Constraint");
    wait_for_widget(world, "Place Constraint");
    world.assembly.active_dialog = Some("Place Constraint".into());
}

pub(super) fn other_half_last(world: &mut BddWorld) {
    click_context_item_last(world, "Other Half");
}

// --- Drive ---

pub(super) fn open_drive_for(world: &mut BddWorld, kind: &str) {
    let name = require_constraint_by_kind(world, kind).name;
    open_relationship_context_menu(world, &name);
    click_widget_live(world, "Drive");
    wait_for_widget(world, "Position:");
    world.assembly.active_dialog = Some("Drive".into());
}

pub(super) fn open_drive_last(world: &mut BddWorld) {
    open_last_context_menu(world);
    click_widget_live(world, "Drive");
    wait_for_widget(world, "Position:");
    world.assembly.active_dialog = Some("Drive".into());
}

pub(super) fn drive_set_expanded(world: &mut BddWorld, expanded: bool) {
    let is_expanded = world.find_widget("Drive Adaptivity").is_ok();
    if is_expanded == expanded {
        return;
    }
    let toggle = if expanded { ">>" } else { "<<" };
    click_widget_live(world, toggle);
}

pub(super) fn drive_set_start(world: &mut BddWorld, text: &str) {
    type_into_widget(world, "Start", text);
}

pub(super) fn drive_set_end(world: &mut BddWorld, text: &str) {
    type_into_widget(world, "End", text);
}

pub(super) fn drive_play_forward(world: &mut BddWorld) {
    click_widget_live(world, ">");
}

pub(super) fn drive_play_backward(world: &mut BddWorld) {
    click_widget_live(world, "<");
}

pub(super) fn drive_go_end(world: &mut BddWorld) {
    click_widget_live(world, ">|");
}

pub(super) fn drive_accept(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    solve_and_refresh_wire(world);
}

pub(super) fn drive_cancel(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

pub(super) fn drive_undo(world: &mut BddWorld) {
    undo_wire(world);
}

pub(super) fn drive_redo(world: &mut BddWorld) {
    redo_wire(world);
}

// --- Modify ---

pub(super) fn open_modify_last(world: &mut BddWorld) {
    open_last_context_menu(world);
    click_widget_live(world, "Modify");
    wait_for_widget(world, "Edit Dimension");
    world.assembly.active_dialog = Some("Edit Dimension".into());
}

pub(super) fn modify_set_text(world: &mut BddWorld, text: &str) {
    type_into_widget(world, "Edit Dimension", text);
}

pub(super) fn modify_accept(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    solve_and_refresh_wire(world);
}

pub(super) fn modify_cancel(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

// --- Recover ---

pub(super) fn open_recover_last(world: &mut BddWorld) {
    open_last_context_menu(world);
    click_widget_live(world, "Recover");
    wait_for_widget(world, "Recover");
    world.assembly.active_dialog = Some("Recover".into());
}

pub(super) fn recover_next(world: &mut BddWorld) {
    click_widget_live(world, "Next");
}

pub(super) fn recover_toggle_highlight(world: &mut BddWorld) {
    let label = if world.find_widget("Unhighlight Problem").is_ok() {
        "Unhighlight Problem"
    } else {
        "Highlight Problem"
    };
    click_widget_live(world, label);
}

pub(super) fn recover_finish_edit(world: &mut BddWorld) {
    click_widget_live(world, "Edit");
    click_widget_live(world, "Finish");
    wait_for_widget(world, "Edit Constraint");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}
