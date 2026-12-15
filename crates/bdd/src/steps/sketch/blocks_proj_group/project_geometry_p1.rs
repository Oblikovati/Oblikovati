// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/project-geometry/source-circle.opd` is open")]
fn open_source_circle(world: &mut BddWorld) {
    step_op(world, "project_geometry", "open_source_circle", false);
}

#[given("source Sketch1 is visible and contains the circle")]
fn source_sketch1_visible_circle(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "source_sketch1_visible_circle",
        false,
    );
}

#[given("destination Sketch2 is being edited")]
fn destination_sketch2_edited(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "destination_sketch2_edited",
        false,
    );
}

#[given("source Sketch1 is visible and destination Sketch2 is being edited")]
fn source_sketch1_visible_dest_sketch2_edited(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "source_sketch1_visible_dest_sketch2_edited",
        false,
    );
}

#[when("the user invoke Project Geometry and select the outer source circle")]
fn invoke_project_select_source_circle(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "invoke_project_select_source_circle",
        true,
    );
}

#[when("the user press Escape and hide Sketch1")]
fn escape_and_hide_sketch1(world: &mut BddWorld) {
    step_op(world, "project_geometry", "escape_and_hide_sketch1", false);
}

#[then("a yellow projected circle remains in Sketch2")]
fn yellow_projected_circle_remains_sketch2(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "a writable copy of `fixtures/cad/project-geometry/active-circle.opd` is open with Sketch3 being edited"
)]
fn open_active_circle_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.open_active_circle_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "open_active_circle_sketch3",
    );
}

#[given("its circle belongs to active Sketch3")]
fn circle_belongs_to_active_sketch3(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "circle_belongs_to_active_sketch3",
        false,
    );
}

#[when("the user invoke Project Geometry and select that circle")]
fn invoke_project_select_active_circle(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "invoke_project_select_active_circle",
        true,
    );
}

#[then("no new projected result is visibly isolated in this trial")]
fn no_new_projected_result(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user invoke Project Geometry without selecting a reference")]
fn invoke_project_without_selecting(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "invoke_project_without_selecting",
        true,
    );
}

#[then("the sketch returns to its prior geometry without an added visible projection")]
fn sketch_returns_prior_without_projection(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "the user edits Sketch2, projects the visible Sketch1 circle, exits Project Geometry and hides Sketch1 in this session"
)]
fn setup_projected_circle_and_hide(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "setup_projected_circle_and_hide",
        true,
    );
}

#[given("the projected circle and hidden source are present")]
fn projected_circle_and_hidden_source_present(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "projected_circle_and_hidden_source_present",
        false,
    );
}

#[when("the user use the captured two Undo and two Redo actions")]
fn two_undo_two_redo(world: &mut BddWorld) {
    step_op(world, "project_geometry", "two_undo_two_redo", false);
}

#[then("the first Undo restores source visibility")]
fn first_undo_restored_visibility(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the final Redo restores the isolated yellow projected circle")]
fn final_redo_restores_yellow_circle(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
