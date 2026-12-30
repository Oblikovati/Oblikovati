// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::new_sketch_tool;
use crate::steps::sketch::model_checks;
use crate::steps::{expect, shell::browser_tree::tree};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the model browser exposes YZ Plane")]
fn two_existing_sketches(world: &mut BddWorld) {
    new_sketch_tool::show_origin(world);
}

#[when("the user select YZ Plane before invoking Start 2D Sketch")]
fn start_with_selected_plane(world: &mut BddWorld) {
    new_sketch_tool::start_with_selected(world, "YZ Plane");
}

#[then("Sketch3 is created without another support-selection click")]
fn third_sketch_started(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch3");
}

#[then("the ViewCube reads RIGHT")]
fn cube_reads_right(world: &mut BddWorld) {
    new_sketch_tool::faces(world, "right");
}

#[when("the user disable Part Look at sketch plane and create a sketch on YZ Plane")]
fn create_without_framing(world: &mut BddWorld) {
    new_sketch_tool::look_at_plane(world, false);
    new_sketch_tool::start_on(world, "YZ Plane");
}

#[then("Sketch2 is created and the oblique view remains")]
fn sketch_keeps_home_view(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch2");
    model_checks::view_is_oblique(world);
}

#[when("the user finish Sketch2 and restore Part Look at sketch plane")]
fn finish_and_restore_framing(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
    new_sketch_tool::look_at_plane(world, true);
}

#[when("the user choose Edit Sketch on that same Sketch2")]
fn edit_same_sketch(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch2", "Edit Sketch");
}

#[then("its editing environment opens in RIGHT view")]
fn edited_sketch_faces_right(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch2");
    new_sketch_tool::faces(world, "right");
}

#[when("the user preselect Work Plane1 and invoke Start 2D Sketch")]
fn select_work_plane(world: &mut BddWorld) {
    new_sketch_tool::start_with_selected(world, "Work Plane1");
}

#[then("empty Sketch3 is created without another support click")]
fn work_plane_sketch_started(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch3");
}

#[then("Finish Sketch retains Sketch3 and Work Plane1")]
fn finish_work_plane_sketch(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
    new_sketch_tool::has_only(world, &["Sketch1", "Sketch2", "Sketch3"]);
    expect::browser_rows(world, &["Work Plane1"], true);
}
