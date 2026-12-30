// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::model_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the model browser exposes YZ Plane")]
fn two_existing_sketches(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select YZ Plane before invoking Start 2D Sketch")]
fn start_with_selected_plane(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("Sketch3 is created without another support-selection click")]
fn third_sketch_started(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch3"], true);
    expect::text_shown(world, &["Finish Sketch"]);
}

#[then("the ViewCube reads RIGHT")]
fn cube_reads_right(world: &mut BddWorld) {
    expect::standard_view(world, "RIGHT");
}

#[given("Part6 is in an oblique Home View")]
fn part_in_home_view(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user disable Part Look at sketch plane and create a sketch on YZ Plane")]
fn create_without_framing(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("Sketch2 is created and the oblique view remains")]
fn sketch_keeps_home_view(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2"], true);
    model_checks::view_is_oblique(world);
}

#[when("the user finish Sketch2 and restore Part Look at sketch plane")]
fn finish_and_restore_framing(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[when("the user choose Edit Sketch on that same Sketch2")]
fn edit_same_sketch(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("its editing environment opens in RIGHT view")]
fn edited_sketch_faces_right(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    expect::standard_view(world, "RIGHT");
}

#[given("Work Plane1 was created 5 mm offset from the planar face")]
fn face_work_plane(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user preselect Work Plane1 and invoke Start 2D Sketch")]
fn select_work_plane(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("empty Sketch3 is created without another support click")]
fn work_plane_sketch_started(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch3"], true);
    expect::sketch_has(world, "line", 0);
    expect::text_shown(world, &["Finish Sketch"]);
}

#[then("Finish Sketch retains Sketch3 and Work Plane1")]
fn finish_work_plane_sketch(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch3", "Work Plane1"]);
}
