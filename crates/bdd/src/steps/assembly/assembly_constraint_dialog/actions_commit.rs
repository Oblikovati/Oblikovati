// SPDX-License-Identifier: GPL-2.0-only
//! Live Apply/Accept/Close, Conflict, and Edit reopening actions for `assembly-constraint-dialog`.

use super::{state::require_last_constraint, wire_ops::solve_and_refresh_wire};
use crate::{
    steps::assembly::helpers::{click_widget_live, double_click_widget_live, wait_for_widget},
    world::BddWorld,
};

pub(super) fn apply_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Apply");
    solve_and_refresh_wire(world);
}

pub(super) fn accept_dialog(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    if world.find_widget("Place Constraint").is_err()
        && world.find_widget("Edit Constraint").is_err()
    {
        world.assembly.active_dialog = None;
    }
    solve_and_refresh_wire(world);
}

pub(super) fn close_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

fn pick_plural_label<'a>(world: &BddWorld, plural: &'a str, singular: &'a str) -> &'a str {
    if world.find_widget(plural).is_ok() {
        plural
    } else {
        singular
    }
}

pub(super) fn conflict_choice(world: &mut BddWorld, choice: &str) {
    let label = match choice {
        "edit" => pick_plural_label(world, "Edit the relationships", "Edit the relationship"),
        "cancel" => "Cancel the operation",
        "accept" => pick_plural_label(world, "Accept the relationships", "Accept the relationship"),
        "undo_suppression" => "Undo this change to suppression status",
        other => panic!("unsupported conflict choice {other:?}"),
    };
    click_widget_live(world, label);
    solve_and_refresh_wire(world);
}

pub(super) fn open_edit_last(world: &mut BddWorld) {
    let name = require_last_constraint(world).name;
    double_click_widget_live(world, &name);
    wait_for_widget(world, "Edit Constraint");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}
