// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part E (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("a temporary Modify command panel opens beside the ribbon")]
fn modify_beside(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "modify_beside");
}

#[then("the panel includes Hole and Fillet")]
fn modify_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "modify_commands");
}

#[then("the Modify panel closes")]
fn modify_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "modify_closed");
}

#[then("the ribbon remains docked on the left")]
fn remains_left(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "remains_left");
}

#[given("the Work Features group is partially visible at the bottom")]
fn work_features_partial(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "work_features_partial");
}

#[when("I scroll down in the floating ribbon group area")]
fn scroll_groups(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "scroll_groups");
}

#[then("the Work Features group becomes fully visible")]
fn work_features_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "work_features_visible");
}

#[when("I select the Work Features group")]
fn select_work_features(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "select_work_features");
}

#[then("a temporary panel shows Plane, Axis and Point commands")]
fn work_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "work_commands");
}

#[then("the same part remains active")]
fn same_part(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "same_part");
}

#[when("I select the Annotate tab on the floating ribbon")]
fn floating_annotate(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_annotate");
}

#[then("the ribbon displays annotation groups including Notes")]
fn notes_group(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "notes_group");
}

#[when("I select the Notes group")]
fn select_notes(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "select_notes");
}

#[then("a temporary panel displays note commands")]
fn note_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "note_commands");
}

#[then("the Notes panel closes")]
fn notes_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "notes_closed");
}

#[then("the floating ribbon displays its 3D Model groups again")]
fn model_groups_again(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "model_groups_again");
}
