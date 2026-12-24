// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part E (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a temporary Modify command panel opens beside the ribbon")]
fn modify_beside(_world: &mut BddWorld) {
    expect::not_implemented("a temporary Modify command panel opens beside the ribbon");
}

#[then("the panel includes Hole and Fillet")]
fn modify_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Hole", "Fillet"]);
}

#[then("the Modify panel closes")]
fn modify_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Modify panel closes");
}

#[then("the ribbon remains docked on the left")]
fn remains_left(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon remains docked on the left");
}

#[given("the Work Features group is partially visible at the bottom")]
fn work_features_partial(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I scroll down in the floating ribbon group area")]
fn scroll_groups(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Work Features group becomes fully visible")]
fn work_features_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Work Features group becomes fully visible");
}

#[when("I select the Work Features group")]
fn select_work_features(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary panel shows Plane, Axis and Point commands")]
fn work_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Plane", "Axis", "Point"]);
}

#[then("the same part remains active")]
fn same_part(world: &mut BddWorld) {
    expect::active_document(world, "part");
}

#[when("I select the Annotate tab on the floating ribbon")]
fn floating_annotate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the ribbon displays annotation groups including Notes")]
fn notes_group(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays annotation groups including Notes");
}

#[when("I select the Notes group")]
fn select_notes(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary panel displays note commands")]
fn note_commands(_world: &mut BddWorld) {
    expect::not_implemented("a temporary panel displays note commands");
}

#[then("the Notes panel closes")]
fn notes_closed(_world: &mut BddWorld) {
    expect::not_implemented("the Notes panel closes");
}

#[then("the floating ribbon displays its 3D Model groups again")]
fn model_groups_again(_world: &mut BddWorld) {
    expect::not_implemented("the floating ribbon displays its 3D Model groups again");
}
